# The Net Under Main

What stands before a change merges, how `merge-net ready` judges a head, and
what the net that follows main runs after each merge. It was a section of
[testing.md][1], which says the rest of how core.nix is tested, and has a
page to itself so a change to the net moves this one and no page other
changes move. It is in short paragraphs for the same reason: to `ready`, two
changes to different paragraphs of a page here are two files' changes, and
neither leaves the other's pass stale. So a change words the paragraph it
belongs in, or begins one, and joins none.

## What Runs Before a Merge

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
(`tools/merge-net/must-run.txt`).

A change to the desktop's shell, its
launcher and notices among it, to a page of another module the test
steps into or the `.js` beside it, or to a file that sets the slices'
weights, runs `vm-desktop-keeps-pace` and `vm-desktop-keeps-pace-in-places`,
the pace area's cases on two machines, first too: a revert mends a slow
launcher, but a person feels it at the next switch, an hour before the
net says so. Each is a test of timing, and nothing in the tool keeps other
runs from its machine, nor the two from one builder, so whoever gates the
change runs each with nothing beside it. Its machine asks its builder to
keep its memory on NUMA node 0
first (`tests/desktop/desktop.nix` says why), so a builder that keeps node
0 from its builds can't start it: the run ends in half a minute with the
driver's connection reset and no subtest run.

A change to a module's source that `must-run.txt` lists with the word
`subtests` owes the VM tests its line names by the subtests that reach
what it touched, as a test that owns one of its files is owed, and none
of them whole: the agents daemon's, `modules/agents/src` with its manifest,
its lock and the source and manifest of each of the four crates it is
compiled with, owes `vm-desktop-launcher-finds-sessions` and
`vm-desktop-looks` so, 72 namings
a day at main's pace of 17 December, where whole they would hold each of
36 heads seventeen minutes for a red a revert mends. No desktop test owns
a crate's source, so on 16 December a change to that one named no VM
test, and the two failed on main for three hours and twelve minutes.
What the daemon keeps of an ask, `modules/agents/src/wants` with
`receipts.rs` and `sources.rs`, owes `vm-desktop-launcher-holds-meetings`
the same way beside those two, since a change to them left it failing on
main for an hour and fifty-eight minutes with neither of the two red.
`merge-net needs` says such tests apart from those that own a file, under
the area and the files that named them, since none owns a file of the
change and which subtests walk it is the writer's to pick. Those four
crates are read by other programs too, so a change to one may be walked
by no subtest of either test; `ready` holds it all the same until each
has passed by a subtest or whole, but for one main quarantines whole, so
its writer runs one subtest of each, which `needs` says. Each test is
given one way to run: one an area runs whole, or that owns a file of the
change and runs whole, is told whole alone. The list `merge-net needs
--touched` gives before any evaluation names each such area and its
files too, and `ready`'s refusal sends its reader to `merge-net needs`
for why each test is named.

Of the VM tests an area names, it names only the ones whose derivation moved from main, since the
rest would give main's result.

A `flake.lock` change that moves only inputs `tools/merge-net/lock-after.txt`
names, mycelium alone today, leaves the lock's area untouched, since no
unit before sign-in waits on them; its VM tests run after on the net,
unless it moves a machine's initrd, which still runs the boot tests first,
or `changed-checks` can't say what it moved, which runs every VM test.

An area whose path is `lock:` and an input's name lists the few tests that
input's lock still runs first: a mycelium lock runs
`vm-desktop-moves-keep-their-window`, since on 4 December one redrew the
window a person types in as a session moved, and the net said so only
after the merge.

A broken node can still hold off sleep, and refuse a reboot or poweroff the
account asks for until it is stopped, but can't stop a machine booting,
unlocking or signing in, and a revert's switch needs no reboot. The list is
read from the change's merge base, so a change asked against main from a
clean tree can't widen it for itself, and `merge-net needs` says why a
lock it keeps runs first.

A change to nix-offload, which moves none, sends one VM test's subtests
through itself with `run-subtests --there` instead.

## What Ready Asks of a Head

`merge-net ready COMMIT`, asked before a head merges, refuses one at which no `changed-checks` run
that built what it named passed, from nix-offload's record of what passed
at each commit.

The harness asks it for a merge itself: `.pi/merge-gate.json`, at the top, names
`merge-net ready` as this repository's merge gate, with sixty minutes to answer in, and
`review_offer merge` runs what it names, with the head as its last word, on a machine whose own
configuration names no other. It reads the file as origin's main holds it, so a change to the
file takes hold once it has merged. Before that file, only a machine's configuration named the
gate, and on 16 December eight merges asked on a cloud machine that named none went to GitHub
unweighed, each refused for the `merge-net/ready` status only a yes writes.

Asked of a head origin's main already holds, it says so and
ends 1, nothing being left to merge, before it asks whether it is main's own.

A yes is said, printed and kept where origin's main, read again, still
stands where the head was weighed against it, or moved and left the head
alone. The yes is then said for the main that was weighed. Left alone is by
paths: main moved no path the head moves, one it took away or renamed
counted as moved, no file either moved names a path the other took away,
and git merges the two with no conflict. Every merge `ready` weighs a head
by is the plain one the host is taken to make (`plain` in
`tools/merge-net/src/gits.rs`), so one ask holds one answer on whether a
head and main merge. What is pinned: attributes are read from a tree with no
file in it; the asker's own list of them, its default driver and the
machine's list aren't heeded; renames are followed and line ends left as
they are; and a file one side adds in a folder the other renamed is a
conflict. So a file marked `merge=union` clashes where both sides wrote the
same lines. What that gives up is the other side: a file marked `-merge` or
`binary`, which git would refuse to merge by lines, merges here by lines, as
it does on the host. No pin reaches two things, so a repository that holds
either has no plain merge made in it, and `ready` says which: a key its
git's config sets under `merge.text`, by which git would start a program for
a file both sides moved, or for one both wrote where a head and main meet at
more than one commit, or make no merge of it; and a line in the repository's
own `info/attributes` that says how a file merges (`merge`, `binary` or
`conflict-marker-size`, a `diff` set with no driver named or unset, by
which a merge weighs a renamed file as text or not, or a mark the list
makes of its own), which git
reads whatever it is told (`tools/merge-net/src/earlier/unpinned.rs`). A
line there that says nothing of a merge, as one naming a driver a file is
shown by or a filter, refuses nothing: a merge reads no key of a driver
so named, so one the config says is no text hides no renamed file from
it. The refusal names the line. What is not pinned stays the
asker's: how many renames git looks for and the repository's replace refs.
No head can write one of them, and
the host makes the merge itself after any yes. The harness's join alone is
made by its run's own words, which leave the repository's own config and
its `info/attributes` read: so it is made only where a plain merge is,
which is asked where those words are handed over and refused apart from
any fault of the join's file, naming the one thing to take out, or, where
it couldn't be read, what kept it from being read, which is mended while
the join's file stays, and
with two pins more than the run has, the driver for a file nothing marks
(`merge.default`) and no merge that makes each file anew by its filters
(`merge.renormalize`), either of which would start a program of the
repository's. Neither key is read, so no way of writing one gets by. A
run's own clone sets neither, so what makes git here join the two
otherwise than a run did is what neither pins: a config git reads here,
as where it has git find no renamed file, or another git. Such a join is
refused as naming a tree git doesn't make here, or one where git makes
none, apart from a fault of its file: with that cause, the command that
names each place that sets it, and the file taken out only where nothing
does (`tools/merge-net/src/ready/harness/join.rs`). The merge `ready` commits
into a writer's tree has no merge of the host's after it, so a tree set to
merge another way is left to its writer and told what sets it so: one of
the settings the plain merge pins, set otherwise in the tree's git, said
with what the plain merge has; how its git lays lines beside each other
(`diff.algorithm`), which a merge of the tree's own heeds and the plain one
never reads; or a file the tree marks to merge by a
driver or by no line, among those the merge may make of what both wrote.
Git reads the mark by the name the merge writes, so a file a side added is
asked of too where that side took away one the other moved and kept, which
is how a rename reads, and the name a file was renamed from is not. A head
that meets main at more than one commit is left as well, and told so: the
files both wrote aren't told there, so a mark could go unasked. The settings
and the mark are read, and no merge
is made by the tree's own git. A tree no plain merge is made in has none
weighed for it, whether or not it is `ready`'s to move, and its writer is
told that what a merge by hand would write over went unread. A merge driver
nothing can start leaves no tree. Where the plain merge clashes in a tree
that merges another way, the
clash is told with what sets the tree apart, since a merge by hand there
may show none (`tools/merge-net/src/ready/brought/way.rs`).

A page both moved stops no yes
where git merges it and no build or check reads it as data: a file whose
name ends in `.md`, and none of these. One named `AGENTS.md`,
`AGENTS.override.md` or `CLAUDE.md` in either case, which a size's ceiling
judges, or `SKILL.md`. One under `harness/`, whose suite reads and counts
its pages. One with a `Cargo.toml` in a folder above it, which that crate
may compile in or its suite read and count, every page under `mycelium/`
among them. `docs/glossary.md`, which three checks read as data. One either
side renamed or took away. The line of the yes names each such page, and the
net's round after the merge reads them joined. Until 17 December
2026 it was by what reaches the change, and a head of `mycelium/` was weighed
again at every move of that folder; that night main moved 70 times in an
hour, a weighing took minutes, and #13662 was weighed whole and green seven
times in seventy minutes with no yes.

Some moves have the head weighed again whatever paths they are. A main that
moved `flake.nix` or `flake.lock`, which every check is built from, a list
of modules or the `lib` outputs the flake reads from a file beside it
(`lib-outputs.nix`), held as when they were the flake's lines, or
merge-net's own files, and a main that doesn't come after the one weighed,
are never read as leaving a head alone. Nor is a move under a weighing one
of whose gates judged nothing of the head, which the head is told. Any head
is weighed again where main moved a `Cargo.toml` or `Cargo.lock` in a folder
above a file the head moves, which that file's crate is built from, and
where the head moves a `Cargo.lock`, or a `Cargo.toml` at the tree's
top, and main moved a file under its folder. A `Cargo.toml` the head
moves in a folder stops no yes so: on 18 December 2026 #15193 moved
one, passed every term of six weighings and was stopped each time by
a file main moved elsewhere in that crate. Main moving that manifest
or the lock beside it stops the head still, so the two land as they
were weighed, and the yes says how many files main moved under the
manifest's folder, the first of them, and to build the crate on the
merge once it lands. A crate
the head's reads by a path is not asked after, and a head that moves
`flake.nix`, `flake.lock` or a file the harness is installed from stands
past a main that moved another file. A head
that moves a file under `mycelium/` is weighed again where main moved a
`Cargo.lock` under `mycelium/`, or a
file the crate's gate is made of, which ready's gate for the crate reads
from main for every head: any file under `mycelium/scripts` or
`mycelium/nix` but the two scripts of the pages and a folder's
`README.md`, which is a page the gate neither runs nor is ruled by,
by the one list a lent gate is held to (`GATE` less `ASIDE` and
`NOTE` in
`tools/merge-net/src/ready/writers/lent.rs`). A head that moves a file under
`harness/` is weighed again where main moved an entry its gate refuses, a
file the package is installed from (`harness/package.json`,
`harness/pnpm-lock.yaml`, `harness/pnpm-workspace.yaml`, `harness/.npmrc`),
a file that gate reads from main for every head (a script or a list at the
top of `harness/scripts/`) or a path its list of judges names. Where that
list can't say, main keeping none, or one that names no path, or one with a
line that names no file main holds, the head is weighed again at a move of
main under `harness/`, where each line of the list lies, and at every move
where a stale line lies outside it. Such a head is told that a head which
mends main's list ends such meetings, what that mend must keep, and to look
first for an open one that keeps each judge, by the command that names each
open head's files, before it puts one up. Where main moved no path under
`harness/` and the head's own paths stand, it is told that its gate asks
nothing of it; past a main that moved one, the weighing made again refuses
the gate's pass whatever the list says, as it does of a head that took a
file main moved into the folder. A pass read at a
join is asked no more than one read at the head, but where the join's file
names no main the one weighed holds
(`tools/merge-net/src/ready/harness/met.rs`). Where the move met the
harness's gate and git can merge the two, the head is told which of those it
was before it is weighed again, whatever else has it weighed again, and that
the weighing made again says what is asked of its writer, but where its gate
asks nothing of it. The move is kept
as a line of `through.jsonl` under a word for it (`met-refused`,
`met-install`, `met-read`, `met-judge`, `met-unjoined`, or for a list that
can't say `met-unkept`, `met-pathless` or `met-stale`), so the causes can be
counted. Such a line counts a meet, and not a weighing the meet alone
caused: it is kept whatever else stopped the yes too.

A move that stops a yes any other way is told to the head with what stopped
it, the first of main's files that did among them, and kept under `stopped`,
or under `leant` where a gate of the weighing judged nothing
(`tools/merge-net/src/ready/weighed/apart/lines.rs`). A `stopped` line bears
a `why` too, what stopped the yes as the head was told it, since `moved`
names only the first three files main moved: so the stops can be counted by
their cause. It is a sentence with the file in it and no fixed word, since
the file is read by a person: a count by cause matches on its words, and a
sentence reworded since is counted apart. Where git makes no tree of the
head and main the head is told that, as where the two conflict, and the
weighing made again says which it was. A main that doesn't come after the
one weighed is no move of main's, and is said as that ahead of any stop.
Until 17 December 2026 such a head heard only that main moved, and no line
was kept.

One move is answered by more than its paths: of the file of held
figures, `tests/rules/held-counts.nix`, by main under the weighing or
by the head. On 18 December 2026 #15215 lowered the figure of repeated
lines from 36943 to 36315 under weighings whose heads it never
touched; each yes stood past it by paths, and main was over the figure
until #15236 put it back. So before such a yes is said, the check of
held counts is built alone at what the head lands as on the main that
is, as it is for a kept yes. A count the head raises over its figure
there stops the yes: the head is told what the count said and weighed
again, and the move is kept under `stopped`. Where the count can't be
made, a head that moves the figures is weighed again too, since
nothing else read its figures against that main; under any other head
the yes stands and the line says it stands uncounted. A main that
moved lines and left that file alone, under a head that leaves it
alone, brings no count.

Lines kept on or before that day may bear older words. `met-unlisted` stood
for the three of a list that can't say, written then at any move of main.
`met-join` stood for every pass read at a join, where `met-unjoined` is only
a join whose file names no main the one weighed holds for the head.
`met-since`, `met-folder` and `met-landed` are written by nothing now. And a
move of `harness/package.json` or `harness/pnpm-lock.yaml` was kept under
`met-read` before `met-install` took the files the package is installed
from, so a count of either across that day moves by a relabel.

What this gives up: two changes that share no path, each green at the main
weighed, can be red together, and that red lands on main, two that
each fit under a held figure neither moved among them. For a head of
`mycelium/`, two that don't compile together both land, and what pays for
it is the whole run made of main once a writer's change has landed, clippy
in it, which says the red to both; and whether a VM test's pass carries to
the merge is asked at the main weighed and not of what main moved since.
For a head of `harness/`, what its suite makes of the two together is said
of main after the merge. Such a yes is said with both mains and kept as a
line of `through.jsonl`, a harness head's under a word of its own
(`yes-harness`) and one that stood past a page both moved under another
(`yes-page`, `yes-harness-page`), so a red main can be laid beside the
heads that stood so. A head that moves a crate's manifest gives up
the same of the files main moved under its folder, which land built
by a manifest no check built them by; its yes is kept under
`yes-manifest` or `yes-harness-manifest`, whatever page both moved
(`tools/merge-net/src/ready/weighed/apart.rs`). Where main moved otherwise,
the head is weighed again at the main that is, five times at most, and then
told to ask again (`tools/merge-net/src/ready/stands.rs`).

Each read of main is a fetch, and a fetch that fails by a cause that passes
is made again before the ask says no yes for it. One cause is a fetch beside
it in the same repository that held the lock of main's name, made again up
to three fetches. The other is a remote that never served the fetch: git
says the connect was refused, or that the remote answered 5xx. Such a fetch
is made again after three seconds, up to five fetches, each said with git's
own words, and the last failure says how many were made. On 18 December 2026
GitHub refused about four connects in ten for a time, and an ask that had
weighed a head for 26 minutes said no yes on its last fetch of main. The
fetch of what a partial clone lacks is made again the same way. Anything
else a fetch fails by, a 4xx among it, is said at once: asked again, the
remote answers the same (`tools/merge-net/src/ready/partial.rs`).

A yes is also written on the head at GitHub, as the commit status
`merge-net/ready`, given twenty seconds, and the yes stands where that write
fails. Since 12 December 2026 a rule on main lets GitHub merge only a head
that bears the status. Each ask reads the head's statuses
before it weighs the head, and says a yes it finds there and whose it is,
`ready`'s or the net's own on a head the net landed. Where it then
refuses the head, at a main that doesn't hold it, it writes a failure over
that yes, so a head `ready` has since refused doesn't keep its yes; a head
with no yes written gains no mark. A no that learnt nothing of the head
leaves the yes: a build stopped at its limit, a main that couldn't be read
again, a machine that keeps no run of the head, a seat where no folder names
the pass of a head's writers' gate, an ask handed to main's merge-net, which
tells its own. The yes stays written after main moves, and
where the no couldn't be written, which is said after the refusal. An asker
inside the harness's fence writes both through its GitHub door, which
carries that one status (`tools/merge-net/src/ready/stamped.rs`,
`modules/pi/github-door/src/judge.rs`).

A yes for a head that moves what the merge tools are built from is
followed by one more line, on every machine: the keeper of main merges
such a head and rebuilds the tools at the merge, so its writer sends
the keeper the head whole by a question and does not merge it. A merge
by another hand leaves the merge-net and the changed-checks of the
machine that merges behind main until they are rebuilt, and the
keeper's line asks `ready` of nothing meanwhile. The line refuses
nothing: the yes, its status and the answer kept stand as they are.
What the tools are built from is `tools/merge-net/tools-built-from.txt`,
a file or a folder a line, which is what the two packages cut their
source from, read from origin's main and never the head's tree; the
keeper's check of whether the tools stand behind main reads the same
file. The lists the tools read from the tree as they run are left off
it, `tools/merge-net/his-side.txt` and the quarantine's entries among
them. A main that keeps no list says nothing, and a list git can't
read is said after the yes, with whom to ask
(`tools/merge-net/src/ready/pull/tools.rs`). What that gives up:
nothing holds the list to the packages but the head that changes one,
and a writer who merges past the line is stopped by nothing.

A yes for a head that raises a held count is followed by one more
line too, said before that one: a raise is read by the reader of what
the gates let by before it merges, so its writer sends that reader
the head whole by a question and merges at its yes. The check of held
counts passes for a head that raises the figure itself, so nothing a
gate builds refuses the raise. A head raises a count where it moves
`tests/rules/held-counts.nix`, holds the count there at a figure
higher than origin's main does, and at another than the commit they
parted at did, so a figure main lowered after the head was cut is not
read as the head's raise; the file is read by git at each of the
three and never from a tree. A figure lowered, a count main holds at
no figure and a head that doesn't move the file say nothing, and a
file git can't read is said after the yes, with whom to ask
(`tools/merge-net/src/ready/pull/raised.rs`). The line refuses
nothing, and a writer who merges past it is stopped by nothing.

A later ask of a head whose status is a yes that names its main reads
that main back, and keeps the yes with nothing built or weighed where
main has since moved no path the head moves, or only pages among them
that git joins clean (`tools/merge-net/src/ready/pull/still.rs`). A page
here ends in `.md`, still stands on main, is none of `AGENTS.md`,
`AGENTS.override.md`, `CLAUDE.md` and `SKILL.md`, is not
`docs/glossary.md`, lies under no folder named `tests`, and is named by
no line of code in what the head and main make joined: a quoted path
after `include_str`, `include_bytes` or `readFile` that leads to it from
the naming file's folder, or a path written out from the tree's top,
from a folder above the naming file, or from that file's folder by `./`
or `..` (`tools/merge-net/src/ready/pull/still/page.rs`). A page in a
crate or under `harness/` is one, where a yes that stands past a move of
main within one ask takes neither. A path main holds as the head's merge
base did is no move. The yes is said in one line with both mains and the
pages, kept as any answer is, and the status is left naming the main the
head was weighed at. It comes after the refusals that cost nothing: a
head main holds, one that crosses main, a pull request held, a file on
the person's side nobody read; and a critical finding a round left since
still refuses. Anything else has the head weighed as before, told which
path it was or what else.

A kept yes is let go, and the head weighed, where main has since moved
a judge, whatever the head moves: a path
`harness/scripts/judged-by-main.txt` names, read from main's copy, or
one of merge-net's own lists, `tools/merge-net/must-run.txt`,
a `.json` in
`tools/merge-net/quarantine/` or a `.pi/merge-gate*.json`
(`tools/merge-net/src/ready/pull/still/judge.rs`).
A pass made before such a move met another judge than the one its head
lands under.
A move of `tools/merge-net/his-side.txt` lets a kept yes go only where
main has since added a line that names a path the head moves, told by
the matching the read itself is asked by: a file by its whole path, or
a folder, which counts no test and no README under it
(`tools/merge-net/src/ready/pull/his_side/added.rs`).
A line main took out, one for a path the head leaves alone and a mark
put on a line or struck from one let none go, since none makes a read
owed that the yes was said without.
The read is asked afresh at main as it is before any yes is kept, so
a head let go here is one whose read already stands, and it is
weighed again all the same.
Where main's list of judges can't say, a head that moves a path under
`harness/` is let go where the list may hide a judge among main's
moves, and no other head is.
A head that moves a path under `mycelium/` or `modules/mycelium/`, and
no other head, is let go too where main has since moved what the
crate's gates are made of: `mycelium/scripts/merge-gate.sh`,
`mycelium/nix/counts.sh`, `mycelium/scripts/writers-gate.sh`,
`mycelium/scripts/writers-gate-address.sh`,
`mycelium/scripts/writers-gate-watched.sh`,
`mycelium/scripts/writers-gate-held.sh`,
`mycelium/scripts/writers-gate-left.sh` or
`tools/merge-net/left-to-the-gate.txt`.
A head that adds a script to one of those gates adds it to that list.

What that gives up: the status is taken at its word, and any login that
may push can write one, so a yes written with no ask stands here too.
The checks that judge the whole tree are not built, as they are at every
merge a head is weighed for, but for one. Where main has moved since the
yes, the check of held counts is built alone at what the head lands as on
main as it is (`tools/merge-net/src/ready/merged/held/recount.rs`): a
count over its figure there that the head raises over what main alone
counts lets the yes go, with the figures said, and the head is weighed and
told its rise and the room. A count over by main's lines alone is main's
own red and the yes stands. Where that count can't be made, on a machine
that builds no check or with a nix that doesn't end, the yes stands and
the line says so: a held count crossed then is said by the net after. A
page a program reads by a path the search can't see, one
built from parts or a folder read whole, lands joined and unread until
main's own run, and one revert cures it.
Main's other moves are asked nothing unless they judge, a lock or the
flake's own file among them.
A move under `tests/rules/` alone lets no yes go, since a held figure
moves with every fold and a stop there would let go nearly every kept
yes: main's own run says a red there after the merge, and one revert
cures it.
Nor does a move of merge-net's own source, though a newer `ready` may
refuse what an older one passed: it moves many times a day, a head that
moves it merges with no other merge under way, and one revert cures a
yes the newer tool would have refused.
A yes of any age stands, and a pull request made a draft since the yes
isn't marked ready again.

A head that moves a file under `mycelium/` merges on its writers' gate as
well: main's copy of `mycelium/scripts/writers-gate.sh`, run at the head
with no tip on a machine lent for builds. `ready` reads the folder that run
left, carried back to where it is asked and named there by
`WRITERS_GATE_OUT`: its log naming the head whole with no tip laid over it
and closed by `rc=0`. It judges by nothing of the `rc.txt` beside the log,
which is the folder's last run's, whatever its head; where the folder holds
no log of the head's, the refusal says whether the folder is there and how
its last run ended. With the word
unset, or naming a folder whose run was another head's, had a tip or didn't
end 0, it refuses and says how to ask again. It reads no folder by default,
since the gate's own default would be met only by a gate run beside a
writer's seat. Where the
log says which copy of the gate ran, that is held to the copies main's own
line has held from the head's merge base on, so a pass run before main
moved the script is still one. The gate judges a head's address by a rule
it reads from main, `mycelium/scripts/writers-gate-address.sh`; where the
log says which copy of that rule it read, that is held to main's copies of
the rule by the same term, and a log that names none is told as holding
none. The part of the gate that runs a step of tests and catches a silent
one, `writers-gate-watched.sh` beside the gate's script, is read from main
the same way and named in the log's line `watched`, held to main's copies
of the part by the same term. Where main holds the part at the head's merge
base and holds it still, a log with no such line is no pass; where that
base is older than the part, or main has taken the part back, the log is
told as owing no such line, so a run from before the part stands for a head
cut before it, and no date ends that. Nothing signs the folder
(`tools/merge-net/src/ready/writers.rs`).

A head made again on main keeps an earlier head's gate and second step
where only pages are apart. On 16 December 2026 #13380 was gated three
times because main rewrote the row above its own in `mycelium/RETRIES.md`:
git merged the two only with a conflict in that table, and the head made
again, its row laid by hand, owed the gate and its second step anew. So
where the folder `WRITERS_GATE_OUT` names holds no log of the head's own,
`ready` reads each other head's log there that is a pass of that head's,
and lends it where git's merge of that head with the new head's base on
main conflicts in pages alone and differs from the new head's tree in
pages alone: the pages the road names below, and a folder's note while no
Rust takes one in for the compiler. A log lends nothing where main moved a
file under `mycelium/scripts/` or `mycelium/nix/`, or the list of checks
left to the gate, between the two heads' bases, since the gate that ran is
then not the one that would run; `protocol-pages.sh` and
`protocol-pages-test.sh` are read as no such file, since the gate is made
of neither. Nor does it where main moved, between the
two bases, a file of the change that is no page: git merges it with no
conflict, but no gate compiled it as it lands, and the road's words, read
from the new head's base, would no longer say so. The earlier head's
changed-checks run speaks for the new head by the same test of trees, as an
earlier commit of a change does, and for that second step what main moved
since the earlier head's base is weighed as before. Where a page
differs, `mycelium-says-its-pages`, `mycelium-protocol-reads-as-one` and
`mycelium-markdown-is-clean` are built at what the head lands as, and
`mycelium-tree-keeps-its-rules` where a note does, so a machine that builds
none of them lends nothing. Nothing of cargo is built for a note: the tests
that read the source run in the run laid on what lands, and the yes says so.
A yes that stands on a lent pass says so: the head that lent it, the log and
each page apart, in the line of the yes and in the status at GitHub. A head
refused for want of its gate is told of each pass in the folder that lends
it nothing, with the file that is no page, and to lay the gate again. A head
that was lent a gate leaves no log, so no lend rests on another. A head
whose own log is in the folder is judged by it alone.

The second step is lent across one change of lines as well: a head made
again once main took the change's own lines out of a folder's note, as a
head that takes every file's row out of the notes does to each open head
that held one. The two are read as one change where their ids are one once
each note the earlier head's change holds is left out of both and the new
head's own change holds no line of any note, so that what lands of each
note is main's, byte for byte. It is lent by the same merge, with the
tree's rules built, and its yes names each note left out. A head whose own
change is the notes keeps its second step the same way with its own side
kept: each note its change holds is the earlier head's, byte for byte, it
holds no other, and the two trees are apart in notes alone. `ready` then
says each row main added to such a note since that the head drops, a line a
row, for whoever lands it to tell the row's writer, and builds
`mycelium-counts-only-fall` as well. No check runs the tests that read the
source alone, so such a head is lent its step only on its writer's word of
them: the writer runs `cargo test --test sources` at the head and asks as
`MERGE_NET_SOURCES='N passed; 0 failed' merge-net ready COMMIT`, and the
yes says the count as that writer's word, which `ready` checks no further.
A head
that adds a line to a note, or whose own lines in a page differ from the
earlier head's, finds no second step
(`tools/merge-net/src/ready/writers/lent.rs`).

A head lent a second step takes the lender's `needs` with it: where main's
moves since the lender's base reach, of the change's files, only files that
step is lent across, `merge-net needs` at the head answers from what the
lender's run named as moved, evaluates nothing, says which head lent it and
keeps that head as `lender` in its line of `needs.jsonl`; a no that rested
on that run says and keeps it as any other answer does. The step is lent
across each page of mycelium's, one the two heads are apart in and one git
merged with no conflict alike, and across a note that is apart or left out;
a file main and the change changed apart stands as two files would, as it
does for the step. The head's change holds no file the lender's doesn't, so
no VM test moves with it that didn't with the lender's, with one limit: a VM
test main has added since the lender's base, or turned to read a file of the
change, is named by no run of the lender's, as it is by no earlier commit's
run for a head main moved nothing of. Where main's moves reach any other
file of the change, or code of a crate the change has a file in, `needs` is
asked of the head itself, as it is where only a gate was lent, and says
which file as it goes on to evaluate, or as `ready`'s own ask of it is
refused: an ask that answers with neither says nothing of it. A head
that keeps its own side of the notes is lent the step, and so the `needs`,
only on its writer's word, asked through `ready` or not: the word goes
before the one command it is given to, `ready`'s own `needs` takes it
along, and with none before `merge-net needs` at such a head, it evaluates.
On a machine that builds none of the checks that read a note the word lends
nothing, so none is asked for there: the head is told to ask where they are
built.

changed-checks leaves to that gate the checks
`tools/merge-net/left-to-the-gate.txt` names at the head's merge base, which
build the crate again to run the tests the gate runs (`docs/testing.md`). So
where that base's list names a check, `ready` holds the pass to having built
the library as well, by the head's own log: it says which copy of the gate
ran, which is then main's, red where the build compiled nothing of the
head's, and it holds a line opening `lib-build-rc=0`, which the gate writes
as that build ends well. A head that moves nothing compiled under the
crate's folder builds no library there: the gate lets it off the library's
tests, the command's and the doc tests
(`mycelium/scripts/writers-gate-left.sh`), and its log holds a line opening
`left to the landed run:` in that build's place, which `ready` takes as it
takes the build's, where the head the line names is the one asked of, and
says with its yes. What that gives up: no test of the
library runs on such a head before its merge, so the checks left to the
gate first run on the main that holds the merge, where a red is one revert
by the head's writer; and the line is taken at the log's word, as the rest
of the log is. The log alone is still the pass. The checks left
are built on what merged, by the set mycelium's keeper lays at the newest
main that moved the crate, which may hold several merges and is where what
only an optimised or a static build shows is found. The crate's test
programs that read a file by its path are not given up: they run before the
merge in the checks of `mycelium/nix/checks.nix` that run tests once their
lints end, and the check `no-check-left-unbuilt-runs-what-the-gate-leaves`
fails where a list here leaves one of those unbuilt.

A check `tools/merge-net/left-to-the-net.txt` names first on a line is built
by no run before a merge, whatever the change moves; the line's second name
is the twin a gate builds in its place (`docs/testing.md`). The net builds
such a check as it builds any, at each main that moved it, and holds its
failure as any check's. `ready` reads no list for it: it says again, with its
yes, each line in which a run the head merges on said what it left
(`tools/merge-net/src/ready/own/left.rs`). A check
`tools/merge-net/left-to-the-merge.txt` names first on a line is said left in
the same line and built the same way at main: a run before a merge that must
build mycelium's tests builds its twin, the debug build, in its place, unless
the change moves what says how the crate is built (`docs/testing.md`).

Such a head is held to mycelium's counts as well, which no pass carries:
`ready` runs main's copy of `mycelium/scripts/merge-gate.sh --lists`, in the
`mycelium` folder of the checkout it is asked in, on the commit the head lands
as, saying each ask as it begins and stopping one five minutes past the bound
on the script's build. It ends 0 where no held count rises and no waiting list
grows. It ends 1 where one does, and 4 where it judged nothing of the commit,
its last line saying what was missing and whose that is to mend; any other end
judged nothing either. So where it says no yes, `ready` asks the same of main
itself. A yes there leaves the head's line its own, and the head is refused in
the script's words, with the lines it said above its last. A main that ends on
the same line is main's own red, and nothing judged of either is the machine's
or the checkout's, as where it holds no `mycelium` folder: each is said and
holds nothing. Where one ask judged and the other judged nothing, as one
failed fetch makes them, that one is asked once more; still so, the head gets
a no that learnt nothing of it, to ask again. The script fetches main itself,
so where main moved since `ready` read it and no yes was said of the head,
what was said is of a main that is gone: it is told as that, never as main's
own red, and the weighing `ready` makes again over a main that moved asks the
counts over the newer. A yes of a head that moves `nix/counts.sh`, the
reader of pages that rule runs from main's tree (`nix/pages.sh`) or
the script reads nothing of that move, and says so. Where a head brings its own
`nix/counts.sh` the script may build the head's reader, for ten minutes unless
`MERGE_GATE_BUILD_SECONDS` says otherwise
(`tools/merge-net/src/ready/lists.rs`).

Such a head is also told which of three roads it is on where main moved
under it since their base, as `mycelium/AGENTS.md` sets them. Main moved
none of the files it moves under `mycelium/`: a gate and a second step
that passed stand and nothing is run again. Main moved pages alone,
`PROTOCOL.md`, a page under `protocol/` or `RETRIES.md` or a row's file
under `retries/`: the three programs that read the pages, the pages' own cases
(`mycelium/scripts/protocol-pages-test.sh`) and rumdl are still to run on
the merge's tree, and the library's tests with them where the head touches the
crate's code and no earlier merge's tree was run. Main moved any other of
its files: the library's tests whole and each test program the head adds
or changes are. A run made on a merge's tree since main last moved one of
the head's files is not asked again. The last two hold only where git merges the two
with no conflict and each shared file's change has one id at the head and
over that merge, by `git patch-id --stable` of its diff taken from the
folder; `ready` makes each id both ways and says the first twelve, each
cut to twelve letters, with the main it read, the base and the merge's
tree, so a landing line can quote them. The three lines around each
change are asked of git by their count (`--unified=3`), whatever the
asker's `diff.context` says: they are what moves the id of a file
never read by its own lines. A file whose id moved is read
once more with no lines around its change (`--unified=0`) where it is
Rust under the crate's `src` or `tests`, the old-words list or the
folder's prose, a page, a folder's note no Rust takes in, the folder's
binding or other Markdown outside `scripts/`, `nix/`, `src/` and
`tests/`,
since git's id carries three lines around each change and a line main
laid beside the head's own moves it with no conflict, though none of
the head's own lines differ: the same both ways then, the head keeps
its gate and its second step, no owner's read is asked, and both ids
are said both ways.
What main laid beside a change in Rust or the list is judged by what is
still to run on the merge's tree, as of any file main moved. No run
reads prose for its sense, so of each such file the head is told that
plainly, and its landing line names the file for mycelium's lead, who
reads what main added to them: each is named, however many, as each
file whose id moved is said with both its ids. A script of the second
step holds one sentence of the folder's binding to the tree, so
wherever main moved `mycelium/AGENTS.md` that script, the pages' own
cases, is still to run on the merge's tree before what the other
files ask. Any other file is one a build, a check or a test runs and
no run the road asks reads once the two are joined, a manifest, a
script, the folder's Nix, the scripts' own note, a bench, which no
test builds, a file among the pages that is no Markdown, the page of
the calls (`mycelium/tests/calls.md`), which the sources' program
holds to the crate's code: two edits a line apart can break a build
that nothing then runs, so its moved id remakes the head, and the head
is told only those kinds are read by their own lines
(`tools/merge-net/src/ready/which/kinds.rs`). A conflict, or a
file whose own lines' id moved too or that git gave none of over the
merge, is told as a head to remake on main and gate again. A merge git
couldn't make, a change at the head it gave no id for, or a search for
Rust taking a note in that failed, is told as a road not read, the
writer's to read, with what git failed at. The merge is the plain one
the host makes, as every merge `ready` asks for is (above), so files
marked `merge=union` are no way to have a conflict read as none.
A folder's note, a `README.md` under the folder's `src` or `tests`,
asks for no test where no Rust under `mycelium/` holds both an
`include` macro and the name `README.md`: where main
moved such notes alone of the head's files, rumdl and `nix/tree.sh` are
still to run on the merge's tree and nothing more, and where it moved
one and another file, the other file says the runs and those two go
with them. A note beside such Rust asks the library's tests outright,
whatever else the head touches, and its moved id remakes the head: the
compiler reads it, and no run the road asks reads what it makes of two
joined edits. Wherever main moved the old-words
list, `mycelium/tests/old-words.txt`, its id moved or not,
`cargo test --test sources`, which holds each line to its file and its
place, is still to run on the merge's tree: it is said before what the
head's other files ask, and with nothing more where the list is the
only file of the head's main moved that a test reads. That program
judges the list by files the head may never move, so its run stands
only on a tree made with the main read, whatever ran on an earlier
merge's tree; where it is asked alone, or beside a note alone, the
landing line is asked for its counts
(`tools/merge-net/src/ready/which/list.rs`). The same program is asked
where the head and main moved a line of the list and the file it counts
between them, one each, though git reads no file as both's: a head that
lowers a file's line while main moves the file, or moves a file whose
line main changed. It is said first there too, with the files named,
and is spared by a run on a merge's tree made since main last moved the
list or one of those files; a head none of whose files main moved is
then told the merge's tree and that program alone, where it would be
told nothing is run again, or that it is remade where git merges the two
only with a conflict (`tools/merge-net/src/ready/which/counted.rs`).
A head that lays the first Rust under `mycelium/` to hold both an
`include` macro and the name `README.md` is told so with its road,
since once it is main a folder's note main moved asks the library's
tests. It is read the same from any folder of the checkout. The line refuses nothing
and reads no run, nor the gate it says stands: the runs it names
are the writer's, on a machine lent for builds, and a head that holds a
merge of main's is read from its base with main as any other
(`tools/merge-net/src/ready/which/mod.rs`).

Beside its road such a head is told whether a run made on a merge's tree
still stands once main has moved past the main it was made with, by four
terms of mycelium's road (mycelium/AGENTS.md), so no writer counts them
by hand. The writer names that main in `MERGED_RUN_MAIN` by its whole
id, a commit of main's own line and no pull's own; with none named
the terms are read since the head's base, which asks more, and
where main moved none of the head's files since a named main, the run
stands as it is. The line says each term passed or failed: (1) git merges
the two with no conflict and each shared file's change reads the same
over that merge as at the head, as the road reads it; (2) in each file
both moved since, no line main changed lies ten lines or fewer from one
the head changed, in the merged file, and where one does, the file and
both lines, the old-words list aside, which the first term holds, and,
in the folder's pages (`PROTOCOL.md`, `RETRIES.md` and each under
`protocol/` or `retries/`), two that are each rows of a table or that a blank line
neither of them laid parts, which are passed over, counted and the
nearest of each page named, since a row reads the same whatever lies
near it, and the programs that pin a page's sentences read it with each
line's end as a space, each pin a sentence of one paragraph;
(3) no name a line the head takes out of a file of Rust under
`mycelium/` defines, and no quoted string a line it takes out of any
file there holds, is in a line main added under `mycelium/` since, and where one
is, the name or the string, the file it left and main's first line with
it; (4) clippy over every target in `mycelium/` of the merge's tree,
as main's check asks it, which `ready` runs itself
where the ask's environment holds `MERGED_TREE_LINTS_HERE`, main moved
a file of the head's since and the three before it passed, a run named
or not. `ready` can't tell a machine lent for builds from one that
isn't, and the lint is minutes of every core, so that word is what says
this machine lints a merged tree: the run road lays a ready with it, an
ask made on a machine lent for builds sets it, and an ask without it is
told the fourth term isn't run here, why, and that it is its writer's
to run.
Each of the three is plain reading of one line: a name is what stands after `fn`,
`struct`, `enum`, `trait`, `type`, `mod`, `union`, `const`, `static` or
`macro_rules!` and the head defines nowhere again, counted as a whole
word; a string is counted as it is written, its quote marks with it, and
one that holds no letter is passed over. Where main moved the
old-words list under a head that moves it, a run that stands past a
main that moved since is told with `cargo test --test sources` still
its writer's to run on the merge with this main, as the road beside it
says; so is a run made before main last moved the list or the file, of
such a line and its file. Where git was asked for the merge and made it
only with a conflict, the line says no run made before stands. The line
reads no run: that the run named was green is its writer's to say, and
its first three terms refuse nothing
(`tools/merge-net/src/ready/which/past.rs`).

The fourth term is run in the merge's own shell: the flake's `mycelium`
shell at the commit the merge lands as, the one `ready` weighs, so a
head that moves the toolchain is checked by the compiler it lands with.
What it runs there is `lints-as-mycelium-passes-clippy --locked`, the
program main's check `mycelium-passes-clippy` runs clippy by
(`mycelium/nix/checks.nix`), which that shell has on its path: `ready`
holds no flag of clippy's, so the lint of a merge's tree is the check's
at that commit, whatever it comes to ask. Clippy stands where
`cargo check --all-targets --locked` did until 17 December 2026, when
main's check stood red for forty minutes on a future that passed
clippy's bound at its head and not joined with main; a tree clippy
passes compiles, so nothing is run beside it. It is run only where main
moved a file of the head's, so a join of two heads that share no file
is still linted first on main. The seconds below are
the compile's, clippy's own being said by its first runs.
The merge's `mycelium/` is laid afresh each ask under the net's state,
as `fourth/tree` (43 MiB), and cargo builds into `fourth/target` beside
it, one folder kept from ask to ask (3.5 GiB after three checks, most of
it the compiler's own record of the crate), so the crates the lock
names are checked once and a tree like the last is checked in less: a
first check took 241 seconds on a machine of 96 cores, the same tree
again 43, and one with its `lib.rs` changed 195. A lock file beside
them lets one ask at a time in. The shell, the fetch of the crates and
the check have 900 seconds between them. A check that passed is said with its
seconds, and a run that stands then lands on it. It isn't run again on a
tree whose `mycelium/`, `flake.nix` and `flake.lock` are those of a tree it
passed on, kept a line each in `fourth/linted`, and is then said as passed
on that tree; what that leans on is that nothing else reaches the crate's
shell or its build. A kept pass that is doubted is forgotten by taking its
line, or the file, away: the tree is then checked again. One that ran and
failed, cargo ending 101 as a line clippy refuses, a target that doesn't
compile or a manifest cargo can't read does, withholds the yes: a merge
clippy refuses is a red at main the minute it lands. Cargo ends 101 for a machine's
faults as well, so a failure is that end where cargo names a line of the
tree an error lies at, or a lock the manifest has left behind, and says
nothing of a compiler killed, a disk with no room or a compiler's own
fault. It is said with the last 8 such lines, each cut to 200 bytes, and
it ends as the head is remade on main and gated again. A writer who
doubts a failure removes `fourth/target` under the net's state, and the
next ask judges from nothing. One that couldn't run withholds nothing
and stays the writer's, said with its why: no nix or no timeout program,
a shell nix couldn't make, a shell with no such program on its path,
crates that couldn't be fetched, an end of
101 that names no line of the tree, the 900 seconds passed, a folder
another ask holds, or a gate before it that refused the head, which is
asked again once that is mended. The check runs as its asker, outside
any sandbox, with the head's own build scripts, and at once, in no turn
among the machine's heavy work; its wrapper and compiler flags are the
shell's and none of the asker's
(`tools/merge-net/src/ready/which/past/check.rs`).

A head that moves a path under `harness/` merges on the harness's gate the
same way: main's copy of `harness/scripts/merge-gate.sh`, called from a tree
at origin's main and run inside the `harness` folder of a tree at the head
with the harness's packages installed, its folder named by
`HARNESS_GATE_OUT` and read where it lies: on the machine that ran it, or
where a kept run's `out` folder was carried back. `ready`
holds it to the same log, to the line of what it judged that the harness's
gate alone writes there, and to the base the log names: where main's
`harness` folder is no longer that base's, the pass is refused
(`tools/merge-net/src/ready/harness.rs`). One such pass stands: a head cut
on another and gated early, over the main of then, once main holds the head
that lay under it. It stands where the base is a commit the head left main
at or before, the log holds the line `held against the base: nothing` (its
run never checked the base out, so excused no failure by it), and main has
moved since that base none of the paths its gate judges by main's own copy.
A gate names as its base main as it ran, which lies past where the head left
main whenever main moved meanwhile, or, where main moved under its run, the
main its whole gate began on: a pass whose base is past that fork is read as
one over it, where main moved nothing under `harness/` nor any of those paths from
the fork to the base, and the line says both commits. Only a commit main
itself was at is such a base, never a pull's own commit that main took in.
Main names those paths itself, a glob a line, in judged-by-main.txt among
the harness's scripts, read from origin's main and never from the head; a
main with no such list lets no early pass stand, nor does a list with a line
that names no file main holds
(`tools/merge-net/src/ready/harness/stacked.rs`). So the heads of a stack
are gated side by side and land one after another with no second gate, once
the harness's gate writes that line and main keeps that list; until both,
each is refused as before. That
gate runs the head's folder
as it stands and merges nothing, so where main has moved `harness/` since
the head left it, or git makes of the two a `harness/` that isn't the head's
own (a file one side took across the folder's edge and the other changed
where it lay), its pass alone lets it by no more. It merges where a kept
run told `MERGED=1` (`harness/scripts/hgate-run.sh`) passed main's rules
over the folder git makes of the two, its `out` named by
`HARNESS_MERGED_OUT` beside the pass's folder: the two moved no path of
`harness/` both, every path of the folder git makes is as one of them left
it, apart from the paths main's own list gives to the rules alone (the
file both-moved-by-rules.txt among the harness's scripts, which the gate's
desk lays: one pattern a line, a path under `harness/` read by git's glob;
`ready/harness/by_rules.rs`) and the paths its second list gives to the
tests that reach them (the file both-moved-by-tests.txt beside it, read the
same way, which no path of the rules' list or of the rules' own folder is
counted under, and whose tests the run runs over that folder once the rules
have passed; `ready/harness/by_tests.rs`), and the run's `merged-HEAD8.log`
names the head, the main it was merged with, the folder git makes of those two, and
main's copy of the rules (`tools/merge-net/src/ready/harness/merged.rs`).
Where a path both moved is the tests', the file must also hold the line
`tests N rc=0` before its last, N being the test files that ended 0 over
that folder, one or more; a file with that line where no such path is lets
no head by either, so a list on a main whose run runs no test weighs nothing.
That main's `harness` is origin's main's still, or it is a commit origin's
main was at since the head left it, since which main has moved no path of
`harness/` that the head moved, those given to the rules alone or to their
tests among them:
on 16 December every landing under `harness/` sent each head waiting beside
it back for another run, and twelve were passed by hand on a run made with
an older main. Either way main has moved none of the paths its list names
since the run's main, and the pass beside it is held only to a base that
main holds. Two things are given up for that, which the net after the merge
is the first to see: a rule that reads the folder whole and fails only on
the head's files beside a later landing's, and a judge that is no rule (a
script of the gate's, a linter's config) moved between the pass's base and
the run's main, which never ran against the head. With no such run it is
refused before any pass is read and told to be made again on main. What
neither run weighs, the tests one side's change reaches through a file the
other moved, the net runs after the merge. A head main has moved past
need not be made again by its writer for a join git makes with no
conflict: a kept run told `MAIN_SHA` gates what git makes of that main and
the head, a commit made by a recipe that names it the same anywhere, and
leaves `join.txt` beside its pass. `ready` holds that file to git (the
head asked about, a main on origin's main's line that doesn't hold it, the
tree git makes of the two, and the same tree landing either way), makes
the commit again and reads the pass, whose log names that main as its
base, and any merged run, which is told `MERGED=1` and that main as
`MAIN_SHA`, as that commit's in the head's place; a refusal there is
worded for the head and names no command at the commit, which is on no
branch; all else it asks stays at the head
(`tools/merge-net/src/ready/harness/join.rs`). A head that owes both gates
hears of both in one ask. Three changes that gate refuses before it judges anything have no pass
to show, and `ready` refuses each outright: an entry
at the top named as the folder is but for case and a `node_modules` at the
top in any case never land, and a `.gitattributes` at the top in any case,
which neither gate judges, lands only by an owner's hand.

A head that differs from main in the two lists that only shrink,
`tests/repository/stands-alone-waiting/` and
`tests/repository/stands-alone-dated-waiting/`, by git's own word and no
list of its files, merges where the rows that
change in each as it lands hold no more lines together than main holds in
those rows. What lands is the tree git merges the head into main as, so a row
main lowered since is no change, a head that lowers a row as main already did
is credited nothing for it, and a head git can't merge into main is refused
until it takes main in. In the dated list no line's day moves later either:
for each day a changed row holds, the lines due that day or later are no more
than main holds due then, so a row lowered by a line lends its day to one line
and no more. The checks that read
those lists fail a file that says more than its row, so until 13 December
2026 a head that added such a line and raised its own row passed every
program. A row that moves with its file goes by, as one row gone and one come
that holds the same. A row written any other way than the lists write one is
refused as unread, a head that owes both lists hears of both in one ask, and
a rise that is meant lands by the lists' keeper's hand alone, the revert of a
merge that lowered a row among them
(`tools/merge-net/src/ready/lists/rows.rs`).

Each commit a head brings past main bears, as author and as committer, the
address most of main's last 200 commits that are not merges bear, or `ready`
refuses the head: this repository is public, GitHub merges a head's commits
as they are written, and no check of the tree reads them. Main's address is
read at each ask and written nowhere, and the refusal says none: it names
the call that lists each commit's, the four names to export and the call
that writes each commit again under them, since a rebase or an amend alone
keeps the author's. A head rewritten so keeps its tree, and so the pass
changed-checks gave it; its VM tests and its writers' gate, held to a
commit's own name, are owed again. Where only the merges among a head's
commits bear another address, as the merge a host makes when asked to bring
a branch up from its base does, the refusal says so and names the two ways
out in place of the four names: the head's other commits written again onto
main, which leaves each merge out, or the merge made again in the head's own
checkout. Where main holds fewer than 20 such
commits, or no one address stands in more than half of their fields,
`ready` refuses on no guess
(`tools/merge-net/src/ready/address.rs`).

A head that meets origin's main at more than one commit, as one that took
main in while main took in a commit under it, is refused before anything
else is asked of it and told to take origin's main in by one merge. Git
here merges such a head with no conflict, and on 16 December GitHub refused
one as a conflict after `ready`'s yes, its whole gate run for a merge that
couldn't come (`tools/merge-net/src/ready/pull/crosses.rs`). As the yes is said,
GitHub is asked whether the head's pull request merges as it stands, and a
head it calls conflicting is refused. Where GitHub hasn't said after a
second asking, or can't be asked, the yes is said without its word and the
head is told so (`tools/merge-net/src/ready/pull/host.rs`).

A pull request someone holds is refused by its number, whatever its head,
and told why and until when. A hold is a line of
`tools/merge-net/held-pulls.txt`, read as origin's main has it and never
the head's own copy: the pull request's number, the hour the hold is void
from, written as `2026-12-17T03Z`, and why. A hold that has to bind before
main's gate would land it goes in the file `MERGE_NET_HOLDS` names on the
machine that merges, in the same shape, and `ready` reads both. A line with
no hour doesn't read, there or in merge-net's tests of main's list, so
every hold ends. While a hold stands GitHub is asked which pull request
the head is of, and a head it can't name is refused as unlearnt and asks
again; while none stands nothing is asked. Before 16 December such a word
lived in a file of whoever merged by hand, and `ready` said yes to a pull
request its writer had taken back
(`tools/merge-net/src/ready/pull/held.rs`).

A head that moves a file where a change can reach the person is refused
until a his-side reader has read it. Those files are the lines of
`tools/merge-net/his-side.txt`, a path or a folder a line, read as origin's
main has it and never the head's own copy; under a folder, a test or a
README doesn't count, and a line its owner ends with a `?` of its own, as
unread, counts all the same. Such a head wants a commit status named
`his-side/read`, a yes,
which a reader writes with `merge-net his-side-read SHA ID`, the commit by
its forty hex digits and the id of the message that says it was read; with
`--no` the reader writes its no, which takes a yes on that commit back. A
his-side reader is a session outside the fence, named by the session that
holds the say on what reaches the person; a writer asks one by a need put
to the mesh about "his-side read" with the head's whole name, and
`merge-net needs` says so of a head that will be asked, while its gate
runs; where git can't say which listed files the head moves, it says that
and why on standard error, so its silence means no read is asked. A reader
inside the fence says its yes by question to one outside it, who writes it. The
yes stands on the head, or on a commit under it that main doesn't hold
where none of the listed files the head moves differs between the two. A
read covers what its reader saw: where main has moved one of those files
since the commit read left it, the read stands no more, whether the head
is behind that main or took it in and kept its own side. The head is then
read as git joins it with main, with no push: its reader ends the id with
`, joined with` and the forty hex of the main read, and the head's own yes
then covers main as far as that commit, so it stands until main moves,
after it, a listed file the head moves. The main named is one origin's main
holds, no older than where the head left main, and git joins the head with
main as it is with no clash; a yes that names anything else, or one found
on a commit under the head, is held as one that names no main. The refusal
names the files main moved, the newest commit of main's that moved one and
the command with the main to name. The
newest commit that bears a status speaks, so a reader's no on a later
commit isn't passed over, and every status of a commit is asked for, a
page after another. The refusal names the files and the command and says
who a reader is, and
`ready` says `his-side: asked` with the count of files, and the commit a
yes stands on where one does, with who wrote it and its id. Nothing is
asked of a head that moves no
listed file, nor of one whose every commit over
main undoes a merge main holds by exactly what that merge changed: a
landing, a merge on main's own line of first parents. A merge that took
main into a branch which later landed is in main too, and undoing it would
drop main's changes, so such a head is read; so is the revert of a landing
that was squashed, which is no merge. A head
that adds lines to the list is asked nothing; one that strikes or changes
a line is asked a read as for a listed file, since the file the line named
is asked of no more once it lands. The list is held to the tree where a
head moves it or a file on it: a line the head adds, or whose file it takes
away, must name a path the head holds, or end with a `~` of its own that
marks it as still to come, and the head is refused with the lines that
wouldn't.
Statuses that can't be read are no yes.

A head made again on a newer main, stacked anew or squashed is a new
commit with none of its own under it, so no status is found for it. Its
yes is carried to it with `merge-net his-side-read NEW ID --carried OLD`,
both commits by their forty hex digits, which anyone may run and the tool
holds: the yes is written on the new head, saying the id and the commit it
was carried from, only where the old head's own newest status is a yes,
the listed files the new head moves are those the old one moved, each the
same in both, and main has moved none of them since the old head left it.
Otherwise it is refused with which of those fails, and the head is read
again. Git must hold the old head, which it does where it was fetched
(`tools/merge-net/src/ready/pull/his_side/carry.rs`).

What this gives up: a carry is asked by hand, since nothing but GitHub's
own record of a push names the commit a head was before; the files are
told by the list as main has it now, so a file listed after the read,
which the head moves, is covered by a yes that was never asked of it; no
more than ten
commits are asked of GitHub, newest first, and a head with more is told
that none of those bears a read, and a checkout
whose origin isn't the watched repository reads no status, so such a head
gets no yes there (`tools/merge-net/src/ready/pull/his_side.rs`).

## A Head Behind Main

A head behind origin's main merges as it stands where
main has moved none of its files since. Where main has moved one, or one
in a crate the change's crates read or are read by, it merges as it
stands all the same where git merges the two with no conflict: its pass
at the head stands, only the checks that judge the whole tree are built
at what it lands as, and what the two changes make together is the net's
to judge after the merge (`tools/merge-net/src/ready/once.rs`, since
2026-12-11). Two changes that pass apart and break together so stand red
on main until one is fixed forward or reverted, and each yes said this
way is kept as a line of `left.jsonl` in the net's state folder.

A few such heads are weighed as they were before that day: one sharing
`flake.nix`, one of the module lists or the `lib` outputs it reads or
`flake.lock` with
main's moves, or a list each change adds to beside another file; one
whose change took a path away that what main moved still names once git
has merged the two
(`tools/merge-net/src/ready/hangs.rs`; until 2026-12-12, any path taken
away); one whose own full run at the head failed or still goes; and any
on a machine that doesn't build the checks' system.
For those alone does `ready` build again,
at what the head lands as, each check the earlier pass's run named, VM
tests apart: one main's moves don't reach builds nothing, and nothing is
taken in. The rest of this section is of that case.

The crates are the head's and main's both, each tree's alone and the two
joined: a crate main added since that reads the change's counts, and so
does a reading the head added. A reading the head dropped counts still
where main has it, which costs a build and no more.

A file git can't show, or crates it can't read in either tree, are taken
as reached by what main moved: a failed read is no empty file and no
tree without crates. A file named in bytes that are no text is one git
can't be asked for by name, and is taken the same.

A weighing that passes is kept with the checks it built, and for a
day it is a pass made at its main: at a later main that has since moved
nothing that reaches the change, as any pass is judged, nor a lock or the
flake's own file, those checks aren't built again,
only the ones that
judge the whole tree and any the weighing didn't build
(`tools/merge-net/src/ready/weighed.rs`). The own lock of one crate is
that crate's file, so it counts only where the crate is beside the
change's; a workspace's lock always counts.

Until ten minutes after it is kept, a weighing stands through what
main has moved since it began that does reach the change, where all of
that is files both moved that no build compiles: another writer's merge
that landed while it ran sends no writer to weigh again behind it, and
main's own run after the merge reads what the two make together.

What is tied to a build is weighed again whatever the weighing's age: a
file in a crate or of Rust or C source, a lock but a far crate's own, the
flake's own file and
what judges a list file. So is a file naming a path the other side took
away. Each weighing heard through a landing is kept as a line of
`through.jsonl` in merge-net's state folder.

The gate's own pass stands the same way, and for longer: where all
that main moved that reaches the change is files both moved that no
build compiles, each of a kind read as it is merged (QML, a script
beside it or prose, and so no nix file), and the commit that passed
was no more than ninety minutes behind main when `ready` first
weighed it, none of the checks the pass named is built at the merge.
That weighing holds ninety minutes more, so a yes may be said of a
pass up to three hours of main's merges old, as a VM test's is. The
checks that judge the whole tree are built, and main's own run after
the merge reads what the two changes make together. Such a pass is a
line of `through.jsonl` too, marked as a pass's, and its first
weighing is kept apart from a VM test's
(`tools/merge-net/src/ready/weighed/pass.rs`).

A head whose pass went stale takes
main in and is gated again
instead. It is told why as it is turned from the merge, but for two
causes that ask nothing of its writer and aren't said: the machine
doesn't build its own checks (`nix-offload/builds-itself`), which is
met before any other, so on such a machine none is said; or it kept no
pass of its own with the names of what it built. What `ready` says
after either is as it was. The others are said, in the order they are
met: a gate goes in the tree asked from, or a run `ready` started at
the head goes on, didn't pass or can't be asked after; git didn't say
what main moved; main has moved a `Cargo.toml` or `Cargo.lock` since
the pass that reaches the change, one in a crate its crates are in, read
or are read by, or one whose folder holds a file of its own
(`ready/rewired.rs`: one that reaches nothing is said as passed over and
turns no head), or the change took a path away, which a file main moved
may name, so the head's run names a check no pass named; the run named a
check nix can't be handed, or no one check; `needs` wasn't heard or
named a VM test that nix didn't answer for, or one the merge builds
otherwise than the head does whose pass at the head doesn't stand, so
no machine switches onto a main whose VM test never ran as merged.

The run `ready` started at the head, while it goes in the tree asked
from, isn't said: `ready` waits for it. Before it weighs the head it
asks whether that run goes, of a head whose run it started and that
hasn't ended. Where it does, `ready` says so, and each five minutes
that it still waits, until the run's log says how it ended, 45 minutes
by the clock at the longest, and then answers as an ask made after the
run would be: a run that passed is the head's own pass, and one that
didn't is said as it was. A run not seen to end in the wait ends the
ask with no yes. A gate in the tree, a run from another tree and one
found stopped as the ask begins aren't waited for and are said as
before: a gate names no head, so waiting for one would hold every ask
made from its tree. The run an ask starts itself isn't waited for by
that ask; the next one from that folder waits
(`tools/merge-net/src/ready/turn.rs`).

Three things end or skip that wait with no weighing of the run. A head
that origin's main already holds isn't made to wait: it is told that
nothing of it is left to merge. A run that stops while an ask waits,
its log left with no ending, ends the ask with no yes and is said to
have stopped: weighing on would start it again under whoever stopped
it. And a manager that says nothing of the run ends no wait: it is
asked three times as the ask begins, and again at each look after.
A log that is there and can't be read says nothing of it either.

Where a nix file is among those
main moved that left the pass stale, `ready` asks nix for the names of
the checks at the commit that passed and at what the head lands as, and
builds each the merge has that the pass lacked too, wherever main made
it, VM tests apart. A check main first made to read the change's files
under the name it had isn't built, nor, where main moved no such nix
file, one it added or renamed outside the crates the change shares with
main, and the net runs it
after the merge, as it does for a head whose files main left alone.

A head that holds main is asked
for a pass there of each VM test `needs` named, as any head is, and what
the earlier pass named is built all the same. So is a head behind main
where nix gives each such test, at what the head lands as, the very
derivation it has at the head: nothing main moved reaches it, so its pass
at the head stands.

Where main's moves do reach one, it runs again at a
head that holds main only where a revert comes too late for it: a test
named to run whole, but for `vm-desktop-keeps-pace` and
`vm-desktop-keeps-pace-in-places`, the two tests
`tools/merge-net/must-run.txt` says a revert mends, and a test of an area
on that list that main itself moved since the head parted from it, which
nothing has run with both changes. A lock main moved by inputs
`lock-after.txt` lets through counts as those inputs' areas and not the
lock's, and an area sent through one test end to end holds none, nor
does one whose tests are owed by their subtests. Nor does mycelium's
own area, whose one test, `vm-desktop-moves-keep-their-window`, the
list says a revert mends and guards no boot, unlock or sign-in: a
head of `mycelium/` names it whole and is held to main by that, and
any other head that has it named by its subtests keeps its pass,
though main moves that folder every few minutes, 320 of a day's 1095
merges, and on 18 December 2026 #14822 waited three hours on it. A
move of main's there that breaks a window's keeping under such a head
is met by the net after the merge. An area that names every test, the
lock moved whole among them, holds that test as any other. A head
held by an area is told the first of main's files there and how many
more main moved, so one file among hundreds isn't read as the cause.
The pace
test's pass at the head, and the pass of any other test that needn't run
again, stands while the
head is no more than ninety minutes behind main, counted from the first
merge main made that the head lacks: a test of 26 minutes, or fifty
minutes of subtests, can't pass at the main of the minute while main moves
every few, so the net runs them after the merge and holds a merge they
fail at. How far behind the head is
gets read once, when `ready` first weighs it, and that answer holds for
ninety minutes of the weighings and asks that follow, so the time `ready`
itself takes, weighing again as main moves, runs a writer's ninety out
only where its builds alone take that long. Past either ninety, or
where git doesn't say when that merge was made, each runs again at a
head that holds main.

A VM test main has since made read the change is not
among those `needs` named there, and the net runs it after the merge, as
for a head that named none.

## The List of Areas

It refuses one, too, that `merge-net needs` wasn't asked of by a merge-net
whose list of areas names for its files what main's does. The list is
built into the program, so each `needs` keeps which list answered, and
`ready` holds that list against main's: a head behind a change to the
list merges as it stands when the newer list names nothing more for its
files, and an answer from a build older than the list speaks for nothing
the list added, whatever base the head sits on.

The list at the head's base is held to main's the same way, file by file, since an area that
arrives with a VM test of its own names a test a head from before it
doesn't hold, and no `needs` there can name it. So a head whose files
main's list has named more for since takes main in and is gated again,
as does a lock change whose base holds another `lock-after.txt` than
main's; for the rest, asking with a merge-net built from main and
running what it names is enough.

That asking `ready` does itself, before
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
too.

## Main's Own Merge-Net

`ready` refuses before any of this, but
for saying that main holds a head already, when
the merge-net asked isn't the one main builds: the program knows each
source file it was built from, as git names it, and says which main
holds otherwise, so a writer landing its own change can't be answered by
rules main has left. An older merge-net builds main's with nix itself,
asks it `needs` where the commit asked of is the one checked out, and
hands it the ask, ending on its yes or no; where nix can't build it, it
refuses and gives the `nix build` that builds main's. One built before 7
December 2026, when the hand-over came in, as a machine's image may still
carry, can't hand anything over: it refuses with that build step, and the
yes main's own then says is written on the host as the `merge-net/ready`
status, where `review_offer merge` takes it for the minutes
`.pi/merge-gate-yes.json` names, an hour, while main moves no path the
head moves; a yes past them, or one main moved a path under, has the
merge ask the gate again. A merge-net handed
the ask that is older too, as where main moved merge-net while the head
was weighed, hands it on the same way, four times in one ask at the most,
and the last one handed it refuses and says last to ask again. One built
at the very main it finds itself older than refuses at once, since
building it again would give the same program.

On the system every merge's checks are built for, main's merge-net is
built for that without its tests, which ran where the merge that put it
on main was gated. They were 52 of the 73 seconds the build took on
9 December, and each writer's first ask after each merge of merge-net
waited them out. On any other system, a Mac among them, the tests run as
it builds, no gate having run them there.

## The Checks That Judge the Whole Tree

It then builds the checks `tools/merge-net/at-the-merge.txt` names
at what the head lands as, the head itself where it holds main and else
the commit merging it into main makes, and refuses a head they fail at:
each judges the whole tree, so two changes that touch no file of each
other's can fail one together, as two did the held count of repeated
lines on 7 December. On 10 December a lock's new rows of
`modules/mycelium/callers.nix` and a change that rewrote the calls they
marked did the same to the check that reads those rows, so
`every-call-to-mycelium-is-where-its-row-says`, which reads the rows'
marks and builds no mycelium, is on the list. So is
`pineapple-reads-an-ending-as-its-node-gives-it`, which holds
pineapple's reading of a stop's ending to the locked mycelium's text
and builds no package: a lock's move and a change to that reading touch
no file of each other's. It reads the source of a locked input, which
a machine fetches once after that lock moves, and a head is refused
where the fetch fails. And so is `stands-alone-waits`, which holds each
file's count of lines naming what builds on core to a kept figure: two
changes that each lower one file's figure by a line pass apart and fail
together, as two do that lower one row of `stands-alone-dated`, which
holds each file taken in while it still names such a word to a row of
its lines and the day they are gone by. `stands-alone` itself is on
the list too, which reads the tree's lines for such a word: a change
that adds a word to its list and one that says that word pass apart
and fail together, and one cut before the check came to read more
files fails alone at main's copy of it. The last is
`disk-account-resolves-the-guards-crates-as-the-guard-does`, which reads
two locks and the manifests between them and builds no package: a
change that takes a crate out of the guard's manifest and one that
turns on a feature of `serde_json` in that crate's own manifest can
fail it together. They are built on the asking
machine, in seconds
where its store holds code-health as the tree builds it and in minutes
where it doesn't, the build stopped at fifteen minutes, or at thirty
seconds for each check it builds where that is longer, up to an hour, however
many nix build it at once; a machine that
isn't x86_64-linux
weighs nothing and says so, and a check the merge no longer has is
passed over, which lets a change rename or drop one; the check
`every-check-weighed-at-the-merge-exists` holds each name on the list
to a check the flake has, so a rename can't leave one unweighed, and is
on the list itself.

Where a builder fails, at the merge or at main, the same
checks are built once more there, under the limit anew, and where each passes
then, what failed did so by chance, which is said for the test's owner; where
they don't, what the first build said is said beside the second's
(`tools/merge-net/src/ready/merged/again.rs`).

Where they fail, ready builds them at main too, though
only after a build that ended by itself: one stopped at its limit, ended
by a signal or never begun says which on the refusal's last line, that
nothing is known of the checks, and to ask again. A signal nix handles
itself, as an interrupt, ends it with a failure of its own, which reads as
a build that ended by itself.

A check main fails as well is main's own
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

A head refused for a held count is told its own rise and the room: how
much higher the count is at the merge than at main, how far main's count
stands under the figure, and how many lines the head folds to fit. Nix's
words name the count at the merge and its figure alone, and on 16
December a head that added 54 lines where main had room for three read
only that the tree stood 51 over. Main's count is read from the log of
main's own build of the check, which nix keeps or says again by building
it once more, and where it says neither the refusal ends as it did
(`tools/merge-net/src/ready/merged/held.rs`).
Where this machine never built the check at that main, it is built
there alone for the first time, fifteen minutes at most, which is said
before it: a refused head's main is built first, but as one build of
every check, which nix ends at the first that fails.
The check says nothing of a count that stands exactly at its figure,
so a count main's log doesn't name is read as standing at the figure
main's tree holds it at, and a head refused over such a main is told
its whole rise and that main has no room.
Where main's tree holds that count at another figure, or at none, the
head moved the figure or brought the count, and is told no rise.

That room is main's as `ready` reads it while it weighs the head, the
main its yes names, and no other.
A head whose rise fitted the room at the main its gate ran on, which
other merges have taken from since, is refused all the same: let in by
that older room it lands main over the figure, and the check of held
counts then fails for every head until a fold lands.
The refusal says that the rise is weighed against that room alone, and
ends on the two ways through: fold of what the head adds as many lines
as the rise is past the room and ask again, or ask again once a fold
on main leaves room for the rise.
A head that adds nothing to a count main is over, or lowers it, merges
with main's red named, as any head does that fails only what main
fails.

Main may still come to count over a figure, three ways: by two heads
weighed on one main whose rises each fitted its room; by a head whose
yes stood past a move of main that left the head alone, and so was
never weighed at the main it landed on, where that move took the room
(`tools/merge-net/src/ready/weighed/apart.rs`); or by a merge `ready`
never weighed.
Main's own check of held counts then fails from the merge that crossed
the figure, until a fold or the figure's keeper brings main back under.

No second block stands
over a figure: its keeper
sets it to main's count and 100 whenever main counts more than 100 under
it.

What other heads pay while main stands over a figure: a run of
`changed-checks` at a tree that holds that main fails on the count's
check, as below, and each ask of `ready` behind it builds main too and
then each failing check alone there, to name main's own red
(`tools/merge-net/src/ready/merged/red.rs`). The fold is no merger's
debt: the net names the merge the count crossed at, and the figure's
keeper asks for a fold or moves the figure.

The net tells the merge that crossed and holds nothing for it (What
Holds Nothing). A yes that took main over a figure is kept there, in
the net's finding for that merge's pull, and nowhere by `ready`.

Two heads asked of at the same main still pass each other, and the net after the
merge is what sees those.

A run of `changed-checks` builds these checks too, since every change
moves them. At a tree that holds origin's main one that fails there
fails the run, as any check does. At a tree that doesn't, each is built
alone, after the rest, and a failure is said under its log and blocks
nothing (`tools/changed-checks/src/lands.rs`): what such a check says
of a tree cut from an older main is no word on what lands, and ready
judges that. On 16 December thirteen heads cut while main failed one of
them, the held count of repeated lines for seven and the size of a
folder's rules for six, failed their runs on it alone once main was
mended, each after everything else was built. The list is read from
origin's main, so a change can't add a name to the list that excuses
it. A head behind main that fails one by its own lines learns it from
ready; where ready is asked on a machine that weighs nothing at the
merge, the net is the first to say. A check off the list that fails at
a head's merge base and that the change moves too still fails the run,
and so does one of these in a run nix-offload sent to an evaluator and
builds itself (`modules/nix-offload/offload/src/changed.rs`).

## VM Tests Held Before the Merge

Last, it refuses a head until each VM test `needs` named for it
has a pass kept at the commit being merged. One kept at an earlier
commit of the same change ran another tree, and counts only for a test
nix gives, at the head, the very derivation it has at that commit: the
same build, so its pass there is one of what the head builds
(`ready/carried/before.rs`). Only a test with no pass at the head is
asked of, once, at the earlier commit whose record was written last
among those that keep its pass, which need not be the newest commit,
among the commits a `needs` answer is carried from; another change's
pass is never read. A pass by subtests stands on the whole check's
derivation being one at both commits: the subtests' own derivation
isn't asked, so a pass made by a subtests runner main has since
changed still counts. A whole check's line may be a failure main's
quarantine list excused when it was kept, so its pass stands only
where that list names no subtest of the test, at the earlier commit's
base on main, that it doesn't name now; an entry laid and lifted
between the two isn't seen. Where the derivations differ, or nix
refuses to say or gives fewer derivations than it was asked for, the
test is owed at the head. Where nix was stopped, killed or never ran,
each test still owed is named with the way to its pass, then `ready`
says to ask again. That no is written over no yes the head holds where
nix's silence is all it stands on; where a test is owed besides, one no
earlier commit keeps a pass of or one whose pass doesn't stand, the no
judges the head as any other does.

What nix said is kept in `built-before/HEAD` under the net's state
folder for a week, a line for each test with the earlier commit and
the derivation at each: an ask after the first reads it and asks nix
nothing, and it is the trace of a yes that stood on another commit's
pass, which the head's own record doesn't hold. It is unsigned, as the
records are. Nix is asked only on a machine that builds the checks'
system and its own checks (`nix-offload/builds-itself`); any other
says that it asks nothing, and where to ask, and counts no earlier
pass, whatever is kept there of what nix said.

A test named to run whole is passed by
its whole check alone, built at a clean tree with `nix-offload there --here`;
one named for the subtests that reach the change is passed by that too,
or by subtests of it sent with `run-subtests --there` and at least one
word, since a run with none only lists them.

Only a `needs` this same merge-net answered, at a clean tree against origin's main, keeps names a
pass is held against: after any other, `ready` says to ask again.

A pass made on another machine counts once that machine's lines for the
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
holds that commit.

A head no run kept here passed at, on which GitHub holds a yes, isn't
told to make the run again here or to copy a record over by hand: the
machine that weighed it keeps its run. `ready` refuses, writes no no
over that yes, and says to ask the keeper of main by a question that
names the head whole, or to take origin's main in, pass the gate at
that head and merge at that yes
(`tools/merge-net/src/ready/unchanged.rs`). A head with no yes read at
GitHub is told how a run is made or brought, as before.

A test main's quarantine list names
whole is said and not held; one it names subtests of is held as any
other. Built alone it keeps no whole pass while those fail;
`changed-checks --build` at the clean tree builds it whole, excuses a
failure in those alone as the net does, and keeps its pass. That run
builds every VM test the change moved and keeps a pass only when all of
it passes; one nix-offload replayed onto a main a lent builder keeps is
kept under the replay's commit, which counts as an earlier commit of
the change does.

Neither record is signed: they keep a lane from forgetting a test, not
from lying about one.

## Review Rounds and Drafts

When no review round read the head, it says so and lets it merge on its green
gate all the same, the round running beside it. Where a round of this
machine's read one of the head's own commits in full, it names the newest
such commit beside that, and concludes nothing from it. A finding marked
critical holds the head all the same: each critical finding the machine
that merges keeps for the head's pull request, through every push of it,
or for a change a round was asked of the head for, stands until
`review_draft decide` settles it there, mended or answered.

The pull request is the one the head heads, before the one the tree's branch is.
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
counts only when its base was given as a commit. A head no round read is
told that a round run on another machine is read here only through a
mirror, and which mirrors were asked.

## Pins

A head that pins code from outside, or changes a file that judges
this, waits until a review round has read it; a lock that only moves
one of ours along its own trunk waits for none. [pins.md][2] says how
each is told, and what is known to go on unread.

## The Same Change at Another Commit

A rebase needs no run of its own when that run passed at an earlier commit of the
same change, by git's patch id of a diff without context lines, so an
edit of main's beside the change leaves it the same, and main has since
moved none of its files. The id only finds that commit: its pass is
carried where the commit, brought onto the main the head was cut from,
makes the head's own tree, so an amend that moves its lines within a file,
which the id can't see, is run again.

A head that changes no file, as a merge whose tree
is its merge base's, has no patch id: it passes by its own run, which builds
nothing, where merging it makes main's own tree and no commit it brings
holds what main lacks: one that merged a branch and kept none of it is
refused, since main would be said to hold that branch. A head that changes
a file, or sits on main with a run of its own, is not asked that.

A file either side moved that names a path the
other renamed or deleted counts as one of them, since a list naming a
script the branch renamed breaks main as surely as a shared edit. The
path is looked for as the tree had it and as a string of code spells
it, with a quote, a backslash or a tab written after a backslash.

A JSON file both changed at different keys counts as two files, as though split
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
subtests once.

Passing at more commits of the same change speaks no
louder: no run saw what main moved since, and on 2026-11-26 a change that
passed at two commits merged as it stood after main moved a file it
shared, and formatting went red on main.

## No Queue

`ready` is a command its writer
runs alone, and its writer merges on its yes: nothing queues a head. A
head that shares files with what main moved merges on its own pass where
git merges the two with no conflict; one that shares `flake.nix`, one of
the module lists or the `lib` outputs it reads or `flake.lock` with it has
the checks its pass
named built again at the merge, by `ready` itself; where that can't be
done, or git can't merge the two, it takes main in, and on the head that makes `ready` starts the run
again itself. Asked with `MERGE_NET_TAKES_MAIN_IN=1` set, `ready` makes
that merge too, in a tree at the head asked
of, on a branch of its own, asked from its top, with nothing uncommitted
or half merged and no run speaking for that head, where git merges main
with no clash and over no file that isn't committed, and says the head it
made and the push left to its writer; any other tree is left as it is
and its writer told to take main in, and so is lock-follows' clone. Asked
without it, `ready` moves no tree, and a writer whose tree it would have
moved is told how to ask: until 2026-12-09 it merged main into a
writer's branch whoever asked. Until
2026-12-07 such a change boarded a merge train, which merged every
change aboard on one run of the merged tree; it was a queue, and two
changes that break each other on main are now mended by whoever landed
second.

Two trees are told more than that. Where a file that isn't committed
stands where the merge writes, or git refuses the move, the writer is
told to move or commit what is named first, since a merge by hand loses
such a file; a tree `ready` leaves for another reason is read for such
a file too, and told of it last. A tree set to verify what it merges,
to take only fast-forwards, or to make another merge than the plain
one, by its strategy or its branch's merge options, is left to its
writer, who is told which setting it was: the merge `ready` makes heeds
none of them.

Each pass `ready` reads there costs a diff of what main moved since its
base, so it reads at most two of a change's passes that share files with
main's moves; a clean pass past those goes unread, which costs a run at
the head, and never lets a stale
pass merge. `ready` holds no head for another's gate: a writer
merges the minute its own checks pass at its head, and one whose pass a
merge then left stale merges on it all the same where git merges the two
with no conflict.

Until 2026-12-07 two changes sharing a file merged in the order their
gates started: `ready` held the later one while the earlier gate ran and
for ten minutes after, and `ready --wait` waited that out. It was a queue
of heads, and it went with the train. A machine switches only
to merged main, and a bad switch is undone by switching back to the
generation before it.

## The Net After a Merge

The rest run after the merge, on the net: `merge-net watch`, which
`modules/merge-net` runs as a daemon, follows main and runs each check
a head changed since the last head it passed, on the builders, twelve at
once: the checks other than VM tests first, since they take seconds, then
the VM tests. A machine with less room, or with more, sets
`MERGE_NET_AT_ONCE` in the service's environment to another count, from 3
to 48. The count is a round's. The quick look beside it runs as many
again. Each search for what broke a test tries up to the count of merges a
step, 24 at most, two runs to a merge, and searches that start one after
another each keep what they took. A few runs more settle beside them, and
up to eight tests that run long go on behind their rounds. So a machine
sizing against a limit allows the most the net may run at once, which is
28 at three, 48 at six, 96 at twelve, 206 at 24, 222 at 32 and 254 at 48,
under the 256 callers a sandbox's door to the nix store takes. The net
reads the count as it starts and says it, with that
most, in its log, and `merge-net status` says the count after. A count the
net can't keep doesn't stop it: one under 3 runs three, which is more than
was said, since a count never means none (the `pause` file below stops a
net); one over 48 runs 48; what is no number runs three; and a count set
to nothing runs twelve. The log and status say which and why. A switch
leaves a running net be, so a changed count takes a restart of the unit,
which loses the runs under way; the round starts again.

A check whose passes took under a minute is asked for with
`NIX_OFFLOAD_CORES=2` in its run's environment. nix-offload doesn't read
the word. A machine that puts a door before it, counting the cores its
callers ask the store for, reads it there, and so lets more of a round's
quick checks by at once: on 2026-12-14 a round built 318 checks, 164 of
them in under a minute, each asking for eight. A longer check, and one no
pass says the length of, says nothing and gets the door's own count, or
what the net's own environment says. A VM test says nothing however quick,
whole or narrowed to its subtests, since it boots a machine that takes the
cores it was made with. The lengths are read from the results again every
five minutes, not for each check.

A branch built before its rebase, or that built only some of
what it named, merges a red check main never ran; on 2026-11-08 four were
red on main by 11:00, and none was caught.

## A Broken Test

A check that fails twice at one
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
them.

The net mends nothing: whoever merged the break fixes it forward or reverts it.

## Holds

Each held test runs first at a new head that moved it, and beside each round at
main's newest head, and its hold clears the moment it passes, with a finding
that names the head it passed at and the head its break was told since. A
pass clears a hold only at a head not before the one its test last failed
at: the hold's `fails_at` once the test has failed again, and until then
the head it failed at when the hold was made. So a round taken up again at an older head
can't clear it past a later failure.

A held test's failure that isn't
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

A hold clears too once main lists its test as quarantined or no longer has it, since no head would
ever pass it. The clear's own write first writes what is owed that git can
place. A failure left owed after that doesn't hold the clear back; one
written does, as it does a pass, so a round taken up again at a head from
before it leaves the hold for a round at a later head.

Two breaks can stand at once: each keeps a hold of its own in the one file, the
later under the earlier's `behind`, and one that lets switches through never
stands before one that stops them.

## A Mac's Checks

A Mac's comparison that fails twice at a merge is told the same
way and holds nothing, as no later head can say it passes. The net compares a Mac's checks only at
a merge whose gate marked a comparison skipped, and a gate on a Linux room asks none: a round whose
unmarked merges moved files a Mac's checks read by name says so in the net's log and keeps
`mac-unweighed.json` in the net's state, which names the head a Mac's checks have stood unweighed
since. The net can't tell a gate that compared them on a Mac of its own, and it goes by name
alone, so a package's sources, which a gate with a Mac counts too, aren't said. Nothing clears
the file: remove it once a Mac has built its checks at a head, and the next such round starts it
again.

## A Folder With a Gate of Its Own

Mycelium's crate lands by its own gate once it is brought in under
`mycelium/`, and that gate's pass is kept on the room that ran it, said by
no commit. So where a merge between a round's base and its head moved
a path under `mycelium/`, the net calls the new main good only once it
holds, at that main, a pass of each check
`tools/merge-net/mycelium-gate.txt` names, moved or not. It reads the list
from the round's base, so a change can't thin the list that judges it; a
merge that changes the list alone is judged by the old one and is the base
whose list judges the next.

A listed check the main doesn't have, or can't evaluate, one that failed
or stalled, and one that passed only because main's quarantine list names
the subtests it failed in, each is a `gate-unpassed` finding with the
check's name and why. None goes on behind the round, and no quarantine
entry excuses one. A main refused so is told as a failed round, and is the
next round's base as a main that failed a test is. Each name it left with
no pass is handed to the next round with the base whose list named it
(What a Round Hands the Next, below), so the next main owes those names
still, whatever the list says by then. A main that puts the folder back as
that base held it, as a revert does, owes none of them, which is the way
out of a refusal no fix forward can pass: a listed check renamed or
dropped lands as a change to the list first, and the rename after it.

Only a check that failed is searched for its merge and held. A main
refused for a check it lacks holds no switch: nothing but its round's
line and the finding say it. A base whose list is absent, or names no check, owes
nothing, which the net says. It reads nothing of what else that gate asks,
its red-first cases and its keepers' yeses.

Each such folder is a row of `FOLDERS` in
`tools/merge-net/src/watch/folded.rs`, the folder and its list. The
agent harness is the second, under `harness/`, by
`tools/merge-net/harness-gate.txt`, which names six of the checks of this
repository that keep entries for the folder's files. Each row is
judged alone: a main owes a folder's gate only where that folder moved,
by that folder's list, and the net says each pass and each refusal by the
folder's name. A main that moved two is good only past both.

## What a Round Hands the Next

A round compares main's newest head with the head the round before it
ended at, whatever that round came to, and runs what main moved between
the two. A round that ended red would leave its red unrun until a merge
moved it, so it hands the next round what it owes, kept in `handed.json`
beside `state.json` (`tools/merge-net/src/watch/handed.rs`):

- each test that failed twice in it, and each that no builder took;
- each test still running behind it, by the head it runs at, until the
  record says how it ended there: a pass lets it go, and two failures hand
  it to the round that reads them;
- each name it left with no pass of a folder's gate, with the base whose
  list named it.

The next round runs these at its own head beside what main moved, in the
round and never behind it. One that fails there again is red at that head
and is searched for no merge a second time, since its search began where
it first failed. One that no builder took has no search yet, and a search
for it begins at the base of the round it first belonged to. A round cut
short, as by a restart, begins again with all it was handed. A test that
stalled twice isn't handed on, nor one main keeps out.

A round where nothing failed and no builder took some test ends as the
others do: its head is the next base, it isn't green, and the next round
runs the test at its own head. Until 18 December such a round was looked at
again at its own head, minute after minute, while main moved on. On a main
that doesn't move, the test waits for the next merge.

Until 18 December a round that failed with a folder's gate unpassed kept
its base, and each round after it ran everything main had moved since: on
17 December one ran some 470 checks across 104 merges for two hours. A
state a build of then left has no `handed.json`, so its first round under
a later build compares from the base it kept. What such a state keeps as
broken in `green.json` no round was handed, so the first round to find no
`handed.json`, or one that doesn't say this was done, runs each test kept
there as failed twice or unheard beside what main moved, once, and hands on
what fails. It is the one time a round acts on `green.json`.

A `handed.json` that doesn't read hands nothing of its own. Its round is
handed what `green.json` keeps as broken, which holds the tests, and no
name left unpassed of a folder's gate, which nothing else keeps: such a name
is owed again by the first main that moves its folder. The net says so and
writes a finding of kind `handed-unread` at the round's head.

## What Holds Nothing

A test that failed before that merge too, or
that didn't exist before it, as when a split moves a failing case under a
new name, is a finding for its owner, and nothing is held. So is one
that fails after a merge that didn't change it, since something outside the
code broke it. So is one that passes at a main after the head it failed
at, since a fix forward has landed. The net asks before a search and before
each of its steps: first, with no build, whether it keeps a pass at a later
main, as at the head of the round under way; then by a build at main's newest
head, running nothing at a head that builds the test as it last failed. A
pass ends the search, and the finding keeps the span's two ends, the main the
failing round compared with (`since`) and the main the test passes at
(`fixed_at`), with its breaker unsought. It asks again before it holds.

A main that counts over a held figure holds nothing either.
`ready` refuses a head whose rise fits no room at the main it weighs
the head on, and main may cross a figure all the same, by two heads
weighed on one main whose rises each fitted its room or by a merge
`ready` never weighed, and a
hold on the merge that crossed would keep every machine at an older
main for lines no one head was wrong to add. So where the check of held
counts fails at a round's head as code-health ends for a count over its
figure, naming one, the round doesn't fail for it: the head is the next
round's base and no switch is held. The failure is read as `ready`
reads it, from the newest run the log of the check's second run holds
(`tools/merge-net/src/watch/over.rs`).

The newest run is read from the byte it began to write at, which the
net keeps in `over.json` as each second run of the check ends. A log
is written on after what an earlier run left there, and a run that
never came to build the check, as one whose evaluation failed, says
nothing a build begins by: read from the log's last such line, its
words were the end of the run before it, and a failure that was
something else passed as a count over. It fails its round as any
failed run does. A count is read only where its name is made of
lower-case letters, digits and hyphens, sixty-four bytes at most: the
name is said in a finding and in the net's lines, and a log that
names a count any other way is read as failing another way.

A run whose start is kept and that wrote nothing named no count
either, so it fails its round the same way: read whole, its log gave
the run before it in its place. A start past the log's end is another
log's, and that log is read from its last line that says nix builds
the check, as one with no start kept is.

A head whose check is read as failing another way for a count's name
alone is said in the net's log as its round ends, with how a count is
named and the log the name is in, never the name. `ready` reads the
same log as a count over, so without the line a head it merged is
read by the net as broken with no word of why the two differ.

The line sends its reader to the log and to nothing in it. The names
are code-health's own, and a case there holds each to the make the
net reads (`modules/code-health/src/held.rs`, which names the net's
rule and is named beside it), so a measure named any other way fails
its change before a figure is held for it and `ready` goes on saying
yes.
What is left to read so is a line the net read otherwise than the
check wrote it, one that isn't the check's, or one a net built before
the tree's rule for a name changed reads by the rule it was built
with: text to read as a log's, with no count to rename.

The merge its search finds is told once: a finding of the kind
`held-count-over` for its pull, naming each count over, its figure and
the head it fails at, and a line of the net's log for the figure's
keeper. A search runs nothing at the last merge to move its check, so
there the head's run is read as that merge's where the check builds the
same at both. While main stays over, a later round finds the check
failing at its base too: it tells none of its own merges for it, holds
nothing and lists the check as quarantined by nothing. That is said
once from each telling on, not at every look, since the keeper's line
is read in the same log.

That holds only while the head fails as the base did. Where a later
head counts over a figure main wasn't over at the base, counts higher
in one it was over there, or fails the check another way, the base's
failure isn't the head's, so the search doesn't end at it: it looks
among the merges since for the one that crossed the second figure,
raised the count or broke the check, a merge where the check fails
only as it did at the base counting as one that passes it. The merge
that crossed a second figure is told as the first was, of that count
alone; one that raised a count is told of the rise, the finding's
count saying under `up_from` what main stood at before it; the one
that broke the check is held. Without that, the second figure's merge
was told to nobody and its count said to be from the first, a merge
that `ready` never weighed could raise a count under the name of the
merge that crossed, and a break of the check at a main over a figure
was listed as one no merge made.

What main stood at before a merge is read at the merge before it on
main's line, where the check's run there reads as a count over or its
counts are kept, and at the search's base otherwise. Read at the base
alone, a merge that raised a count behind one that folded it was told
a rise smaller than its own.

A search names one merge, and a round or a look may hold more than
one to tell: a merge that took a count over its figure and a later
one that raised it, two that each took a count over, or two that
each raised one. So once a merge is told, the head is read against
that merge: where the head counts over a figure the merge isn't over,
or higher in one it is, the search is made again from that merge to
the same head, and the merge it finds is told as any is, of what it
added alone, until the head counts as the last merge told does. Each
merge is settled as it is found, and a search made again that can't
tell which merge it was holds as any that can't. Without that, the
head was the next round's base and failed there as its own head did,
so the later merge's count read as what main stood at before every
merge since: that merge was told to nobody, and a head's line said
its count was from the merge before it.

Which counts main was over at a head, and how high, is read from the
check's log there, which the net removes within three days, so they
are kept in `over.json` too, for the newest thirty-two heads read so:
a main that stands over a figure through a quiet stretch is still
read as over it. Where neither says what the check failed for at the
base, that is said, and the check is listed as any that failed before
a round's merges.

A search reads its base the same way at each step, by the log or by
what is kept. Its aim was read so and its steps by the log alone, so
past a base whose log was gone the search took the base for a failure
of another kind, ended there as at a check that failed before every
merge, and the merge that raised the count was told to nobody. A count
kept with no number is not read as before, since it may stand past
what the search aims at.

The line for the figure's keeper is said before the mark that it was
said is kept, so a net stopped between the finding and the line says it
when the search settles again: the keeper may be told twice, never not
at all.

The line that main stood over before a round's merges is said before
its mark is kept too. Main's merges since the one told are asked of
git before the turn to write `over.json` is taken: git has no limit
of time there, and each end of the check's second run waits for that
turn. And where the merges told for a count, or those that raised
one, aren't kept in `over.json` as the net keeps them, that part is
written anew, which is said: a telling over such a file ended the
thread that settles a search. The heads kept, the counts seen at a
commit and the starts of runs are each said the same way where the
file keeps something other than a list there, with what goes with
it. Each is said as the file is opened for a change, so one that
ends before its write says it again at the next.

A head that passed but for such a count is never said to have passed,
or to be green, bare. The round's line and the green's each end in the
words the merge was told in: each count, its figure, how far over it
main stands, the merge it is from, or that no search has named the
merge at this head, the newest three merges that raised it since, and
that nothing is held; where two figures are
over, that each figure's keeper is told. `merge-net status` says
the same after the head on its `passed` and `green` lines, so the
head is still the line's second word. What each of the
newest eight such heads' lines say is kept in
`~/.local/state/net/over.json`, and the merge is carried to the next
head only while main stayed over in that count from one round's head
to the next. A merge named after a head's round ended is named for
that head and for each kept since that carried the count from it.

A merge that raised a count is named the same way: for the heads its
search ran over, and for each head kept after them that carried the
count on from one of them, whose round ended before the search did.
Named for the search's heads alone, such a head laid the whole count
on the merge that crossed, and so did every head after it.

A merge that took a count over its figure again, behind one that
folded it under while the check went on failing for another count,
is told as one that crossed. The count is then from that merge at
the heads its search ran over and at each head kept after them in the
same stretch, whichever merge they carried, with none of the merges
that raised it before that merge: whichever of the head's round and
the search ended first. Left as carried, the lines of those heads
named the merge that crossed before the fold and said no word of the
one told. Those heads then stand in a stretch of their own, so a
merge told later for the heads before the fold is named at none of
them, and a head before the fold that names no merge yet isn't given
the one that crossed after it.
A merge blamed with no count of its own is told of each count and is
named only at a head that names no merge: it changes no merge a head
names, drops none of those that raised a count and begins no
stretch, so the merge that crossed, told later, is named at those
heads in its place.

A look's search and a round's search for the same check don't both
run: the one handed second is dropped. So a telling keeps main's
merges from the merge it names up to the head its search ran for, and
a head among them names that merge, whichever of its round and the
search ended first.

The newest four merges told for a count are kept, each with those
merges. A head whose round ends after the searches names the one
nearest before it among those told for it: of two, the one the
other's merges list after its own, and the newest told where neither
lists the other. So a merge told since for other heads, as the first
to cross told again or one blamed with no count of its own, takes no
head from the merge it is from, and a head before a second crosser
still names the first. Kept as the one merge told last, such a head
named the merge from before the fold, or none.

A merge that raised a count is said to have raised it only from the
merge the count is from on: one whose own search ran on past that
merge raised what the fold took under, and is named at no head from
it, whichever of the head's round and the two searches ended first,
and though its search settles again.

Whether anything is held is read as the line is said. A round reads
the hold on the check as it ends, not as it began, so a hold its own
search made meanwhile fails the round; and where the search holds
after the round ended, the lines said of that head from then on end
with the hold, not with nothing being held.

Nothing else is loosened. The check failing any other way, a merge the
check failed at another way, and a file that can't be kept each hold as
any broken check: where the head fails for a count over alone and its
merge is held all the same, a line says which of those it was. A hold
that already stands on the check, as one an
earlier build made or one a search that couldn't tell which merge left,
stands until the check passes, and under it the check fails its rounds
as before. A finding names the pull that crossed and no keeper: who
keeps a figure is read from no file, so the keeper learns of it from
the net's log.
An `over.json` that doesn't read, one that is there and can't be
read or holds what isn't text among them, is said as it is written
anew.

Known, and left as they are. A head newer than the head a look's
search ran for, whose own search was dropped behind that one, says
that no search named its merge there, though one was told, and so
does each head that carries the count from it. What a search looks
for a rise past is read at its base alone, so a base whose log is
gone and whose count was never kept is searched for no rise. No merge
is held for the size of what it added: the net holds no figure for a
rise too large to have fitted, so a merge `ready` never weighed is
named and told, not held. A log read with no start kept for its run,
as one written before this was kept, is still read from its last line
that says nix builds the check.
Where two merges under one search's head each raised the same count,
a head whose round ended after both were told names only the later
as having raised it; each has its finding and its keeper's line.
Where the check passed at the merge before the one told, as after a
fold that took main under its figure, the merge is told a rise from
what the search's base counted, though it took the count over anew;
and where it took the count no higher than that base counted, it is
told nothing, since the head then fails as the base did.
Where main's merges from a merge told to its search's head couldn't
be read, a merge between the two that raised the count goes from its
heads' lines with those that raised it before the merge told; a head
between the two that was kept before the search's head names no
merge, since it may stand before the one told; and which of two
merges told came later isn't known by them.
A fifth merge told for one count lets the oldest go, and a head
among that one's merges whose round ends after names it no more.

## Flaky Tests and Quarantine

One that fails and then passes at a commit is flaky, which is a defect in the test:
it goes on `tools/merge-net/quarantine/<test>.json` with its owner, and the net
holds nothing for it until the owner makes it steady and takes it off.
A failure that fails one of its two runs at main's newest head isn't fixed
forward but flaky there, so it is listed at that head the same way.

Before a merge, `changed-checks`, `run-subtests` and `merge-net needs` read
that list from origin's main, so a branch can't quarantine its own failure:
a quarantined test still runs, but its failure is said and blocks nothing.
The net reads the list at its round's head and at main's newest head, so a
test listed while a round runs is searched for and held no more.

The net lands each listing as a change of its own, which no `ready` is asked
of, so it writes the `merge-net/ready` status the rule on main asks for
itself, before it asks GitHub for the merge. The status says the yes is the
net's own, for the branch it pushed and the main that branch was made on,
and it is written on one commit alone: the one the net cut, checked and
pushed in that land, which the merge is then asked for by name. No other
code can name a commit for it: what names one is made only by the land
that pushed it (`tools/merge-net/src/world.rs`). From
12 December, when the rule came, until the net wrote it, GitHub refused
each of the net's merges and three listings stood open and unmerged. What
stands behind the net's yes is less than `ready` weighs: the listing's
checks passed on the commit it cut, or failed only as main's did, and
main's newest head was merged in after with no check run again. A write
that fails stops no merge, and a refusal that still comes is said in the
net's finding in GitHub's words, with why the yes wasn't written after them
where it wasn't (`tools/merge-net/src/watch/vouched.rs`).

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

Each listing lands from a branch of the net's own, `merge-net/quarantine-`
and the test's name, which GitHub takes away once its change merges. The
net ends the ones that don't. A land that stops after its push with nothing
to merge, its checks failed or unrun, main's newest head not joined, or no
change opened, takes the branch from origin there and says so in what it
failed with; a change an earlier try left open on that branch closes with
it, as GitHub closes any whose branch goes, and the next try cuts both
anew. A change GitHub refused to merge stays open with its branch, to be
read. Before each land the net asks GitHub of every other branch on origin
under `merge-net/`, and takes each whose change closed unmerged with the
branch's commit as its head and no change of that branch open, by a push
that goes through only while the branch still stands at that commit, so one
pushed to since stays; what it took, and what it couldn't, is said in that
land's log, and stops no land. A branch with no change at all is left: a
land between its push and its change looks no other way, so one a net that
died mid-land left stands until a hand takes it. Until the net did this
nothing ended such a branch: the listings of 13 and 14 December stood on
origin until a hand closed their changes on the 18th
(`tools/merge-net/src/world.rs`, `tools/merge-net/src/pulls.rs`).

## Stalls and Runs That Ran Nothing

A run the net stops, past two hours on a builder or silent there for
thirty minutes, is a stall, not a failure (the wait for a builder counts
for neither): one stalling twice at a commit is a finding, and no
merge is blamed for it. A search its stalls leave unsettled holds no switch:
its test is kept in `~/.local/state/net/unsettled.json` and runs first at the
next head, as a held test does, since only a test's own output earns a hold.

A run that ran nothing is no failure either: one no builder took, one whose
builder couldn't fetch the commit's own source, or one the nix store on the
net's machine kept from building is tried again two minutes on, fifteen times
a round in all, then left for the next round, and the net's journal says when
it was the store. The store keeps a run from building where no daemon
answered at its socket, where it wouldn't take
the run's connection, or where it couldn't clear a path to make it again
because something on the machine held the file (nix's `cannot unlink` with
`Device or resource busy`); the journal names the path, since a held path
stays the machine's to mend. Only what the run itself wrote to its log
is read for that, and a line saying a build failed outranks it. A quarantine
whose own checks no builder took, or that the store shut any build of out, says
so in its finding, and its test is listed the next time it is found flaky. A
store that drops a connection mid-build says other
words and fails as before.

A run that ends on nix's own line `error: cannot connect to socket at`
a path, with `Connection refused` or `No such file or directory`
after it, found no nix daemon to ask. It is not run: it counts as no
failure, names no merge and holds nothing, and it is sent again by
the same count. Since every run on the machine ends so until its
daemon is back, the run first waits, asking `nix store info` every
fifteen seconds, until nix answers or nothing needs the run. The
net's log says it three ways, each once for all the runs that wait:
"this machine can't ask nix, seen since" a time of day, with the run,
its line and its log; "this machine has not asked nix since" that time,
once it has lasted thirty minutes, with how many runs wait and that
main is unread since then; and "this machine asks nix again", with
when nix answered, how long that was and how many runs ended unasked.
The first two end on what a session can do: ask the machine's keeper
to start its nix daemon. The time is when the net first saw a run end
so, not when the daemon stopped. An outage that has lasted thirty
minutes is a finding of kind `unwatched` for the net itself as well,
written once for the outage with when it began and how many runs
wait, since the log alone reaches no session: the log then says
"this outage is told as a finding", or once that the finding
couldn't be written, and each ask after tries again. Nix answering
again is said in the log alone, which is what ends it. The running
net holds the outage, so one restarted inside an outage counts its
thirty minutes from the restart. Where `nix store info` answers at
once, the line was said of another store or the daemon is back, and
nothing is said of an outage. A run still waiting when another run's
ask found nix back, whose own next ask finds it away again, begins
the next outage and says so. A run sent to another machine that ends
there on any of the store's three ways isn't counted where the plan
counts failures there: the net's log says "the nix store on" that
machine, why, and "so it built nothing", and the run is made here. A
socket the net's user may not open is a machine set up wrong, which
no wait mends, and fails as before.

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

## Rounds, Long Tests and the Quick Look

A failure already found fixed forward at a head isn't searched again when a
restarted round hears it. A round ends with its tests: its searches, and the
PRs that list its flaky tests, settle beside the rounds after it, each kept in
`~/.local/state/net/settling` until done, so a restarted net takes them up
again. A test that runs fifteen minutes or more runs behind its round the
same way: the round ends on its other tests and says which go on behind it,
and what such a test comes to is settled as the round's own are, a failure by
a search and a flake by a list handed on in its place.

A round's pass is said of the tests it ran, and a round runs only what its
head moved, so a round that leaves tests behind it says its head isn't said
green before they end there, and what a head is reaches back past its own
round. A head is green once four things hold:

- its round passed;
- each test handed to run behind that round passed there, on a first run or a
  second, or failed twice where main keeps it out, which the line names apart
  from those that passed;
- each test still running behind an earlier round, which this head's round
  didn't run, has passed there;
- no test is broken that this head's round didn't run: one that failed or
  stalled twice at a head, or no longer evaluates there, and hasn't passed at
  that head or a later one since; one of which nothing was heard, below; or
  one a hold stands on. A test that failed twice in a round runs again in
  each round after it until it passes. One that stalled twice, or that no
  longer evaluates, runs again only where a head moves what it is built
  from, so a round can pass at a head broken so still.

The net says a head green then, once, in one line, and keeps it in
`~/.local/state/net/green.json` with what it still waits on and what is
broken; `merge-net status` prints it as `green`. A head that can't become
green is said not to be, once, with why, and a green never moves back to an
older head. What the net can't know it leaves unsaid: a run behind a round
that a later round took to its own head, because that head moves the test,
is never heard of at its first head, so that head is never said green, and a
later one whose round didn't run the test waits until it is heard at a head
between the two. A run behind a round that no builder took is run again at
its own head as the next round begins, and its head is said green once it
passes there. Only the newest eight heads are waited on: a head let go with
a test still unheard takes with it each head after it up to the first that
ran the test, which is said, and where no head since has the test's result
it is kept as broken until it passes or runs in a round that does, as is a
test no builder took in its round, until the next round has run it. A file
a build from before 18 December left may hold a head whose
round failed with a folder's gate unpassed and kept its base: what passed
at such a head mends no break and frees no later head. Only a
pass mends: a test that fails twice where main's list keeps it out leaves a
break standing until a round passes at a head whose own list names the test.

A net that finds no file, as the first build that keeps one does, or one it
can't read, which is said, begins from the runs behind rounds the settler
still keeps, each waited on at its head, and from the failures it still
searches for and the tests a hold stands on, each kept as broken at the head
it failed at or, where a hold names none, at the merge it blames. The rest of what had broken
with no hold made is forgotten with the file: a stall, a test kept as
unheard, and a check that no longer evaluates. So the first green after the
net begins so, which only an unread file has a line for, is of what ran
since. What can't be written is kept in the net's memory until a write
lands, and a green isn't said before it; a net stopped in that stretch
begins from the older file. Nothing
reads the file to decide anything. The `passed` that `status` prints is the
head the next round compares with, which a round that failed sets too.

The net's green is of the net's own round and what ran behind it. It is not
the ref `refs/mycelium/green`, which mycelium's own checks at main move and
which may stand at another head the same minute: a lock or a node takes
mycelium at that ref alone.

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
figure, after those `elsewhere.json` sends to another machine, which it starts
ahead of them all: such a test waits on that machine and on none of the net's
builders. No more start at once for it, unless the file sends every test of a
kind, as below, and a listed test that is built on the net's machine after all
keeps the early place.

Up to eight such tests run at once, over the count a round runs at, and a round
leaves no more than have a place there, the longest first of those new to it.
A test with a run already behind a round keeps its place, and a further long
test runs in its round, which says so: it is judged sooner there than it would
be waiting for a place.

A test named in `elsewhere.json`, in the net's state folder, has its first
run at each commit asked of another machine, where the net's machine keeps
folders that runs are asked through. The net lays a `run.sh` there, pinned to
a machine the file names, and counts only a pass, and only where the run says
the commit, the check, the machine, its exit, its log's hash and the
derivation it built: the commit, the check and the derivation as the net
asked and evaluated them itself, a machine whose name is the one it was
pinned to or ends with it past a dash, the exit written at its end, and the
hash of the log as
carried. A run that failed there, one that says less, and one not back within
twice the quiet seconds the file gives its test are built on the net's own
machine as before, and so is every later run of the test at that commit:
unless the file gives `alone`, below, a test fails, is held flaky or is
listed only by runs the net made itself.
After a run that wasn't back in time nothing is sent for an hour. The net's
log says each of these, and a round's line names the machine each such pass
was counted from. With no file, nothing is sent, and a file that names
machines with no line pinning a run to one, or two machines a run on one of
which would be taken for the other's, is refused whole.

The file may also send every test of a kind, and count a failure where it was
made. `every` is a table of how a test's name opens, each with the quiet
seconds of a test that opens so: `vm-` sends every VM test and an empty
opening every check, the longest opening that fits a name gives its seconds,
and a test's own row in `tests` comes before any, so such a file need give no
`tests`. A narrowed test and a Mac's comparison are never sent, whatever
opening fits their names. Such a file need pin no run to a machine: a pass is
counted from whichever machine says it took the run.
A round then runs its own count and as many more as the file's `at_once`,
since a test waiting on another machine costs the net's own nothing. That
round builds no more of its tests on the net's machine at once than its own
count, and names no more of their derivations at once ahead of sending them:
a day no machine takes a run is a slower round, not a heavier machine. The
count is the round's from its beginning to its end, whatever becomes of the
file meanwhile, and it holds the round's tests alone: a search, the quick
look beside a round, a settling run and a pass made again wait for none of
it, as before. A test that waited for its place is not said to have run the
longer for it, and one a hold came for while it waited to build is not begun
once it next asks, every five seconds, unless a place frees first; one that
waited to have its derivation named goes on to be sent. `alone`
is a list of one comment line or more. Where the file gives it, a failure that says all a
pass must is counted, the first of the two that make a test red, and the
test's second run goes to another machine too, whole, with those lines under
the first line of its `run.sh`, by which the machines' keeper gives it a
machine that runs nothing else. A second failure there is the red where
another machine made it than made the first, and a pass there is a pass on a
second run. A second failure from the machine that made the first tells the
test's failure from that machine's own no better than the first did: it is
not counted, its log left where it was carried, and the run is built on the
net's machine. Which machine takes a run is its keeper's to say; where the
file pins none the net names none, and where it pins, the second run is
pinned as any other is, to the first failure's machine too. A second run not
back within its time is
built on the net's machine and keeps no other run from being sent, since it
waited for a machine to stand empty. Without `alone`, a failure counts only
as made on the net's machine.

A pass counted so says the other machine was asked for the net's own build,
not that the two build alike. So the net builds one counted pass in ten on
its own machine too, and the first from a machine it hasn't held against its
own yet, each known by its name and its own id, so a machine made anew is
another. The run is made beside the rounds and holds none. One that fails
there is made once more: a pass then is said as a pass on a second run, and
a second failure says the machines build apart, with the three logs' hashes,
and takes `elsewhere.json` away, kept as `elsewhere.differs.json`, so nothing
more is sent until its keeper lays it again. A run no builder took, or that
never ended, is no failure: it is tried again later, three times at most. A
failure only in subtests main lists as quarantined counts as a pass, as in a
round, and a run that built nothing, its build in the store already, is said
as no run made. A paused or held net starts none. Each run's note under
`elsewhere/` keeps what became of its pass, and `again/` keeps the count, the
machines a pass was made again between and the logs of two runs that failed.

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

[1]: testing.md
[2]: pins.md
