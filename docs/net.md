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
weights, runs `vm-desktop-keeps-pace` first too: a revert mends a slow
launcher, but a person feels it at the next switch, an hour before the
net says so. It's a test of timing, and nothing in the tool keeps other
runs from its machine, so whoever gates the change runs it with nothing
beside it. Its machine asks its builder to keep its memory on NUMA node 0
first (`tests/desktop/desktop.nix` says why), so a builder that keeps node
0 from its builds can't start it: the run ends in half a minute with the
driver's connection reset and no subtest run.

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

Asked of a head origin's main already holds, it says so and
ends 1, nothing being left to merge, before it asks whether it is main's own.

A yes is said, printed and kept only where origin's main, read again, still
stands where the head was weighed against it: where it moved, the head is
weighed again at the main that is, three times at most, and then told to ask
again (`tools/merge-net/src/ready/stands.rs`).

## A Head Behind Main

A head behind origin's main merges as it stands where
main has moved none of its files since. Where main has moved one, or one
in a crate the change's crates read or are read by, `ready` builds again,
at what the head lands as, each check the earlier pass's run named, VM
tests apart: one main's moves don't reach builds nothing, and nothing is
taken in.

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
(`tools/merge-net/src/ready/weighed.rs`).

Until ten minutes after it is kept, a weighing stands through what
main has moved since it began that does reach the change, where all of
that is files both moved that no build compiles: another writer's merge
that landed while it ran sends no writer to weigh again behind it, and
main's own run after the merge reads what the two make together.

What is tied to a build is weighed again whatever the weighing's age: a
file in a crate or of Rust or C source, a lock, the flake's own file and
what judges a list file. So is a file naming a path the other side took
away. Each weighing heard through a landing is kept as a line of
`through.jsonl` in merge-net's state folder.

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
the pass, or the change took a path away, which a file main moved may
name, so the head's run names a check no pass named; the run named a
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
named to run whole, but for `vm-desktop-keeps-pace`, the one test
`tools/merge-net/must-run.txt` says a revert mends, and a test of an area
on that list that main itself moved since the head parted from it, which
nothing has run with both changes. A lock main moved by inputs
`lock-after.txt` lets through counts as those inputs' areas and not the
lock's, and an area sent through one test end to end holds none. The pace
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
refuses and gives the `nix build` that builds main's. A merge-net handed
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
lines on 7 December. They are built on the asking machine, in seconds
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

Two heads asked of at the same main still pass each other, and the net after the
merge is what sees those.

## VM Tests Held Before the Merge

Last, it refuses a head until each VM test `needs` named for it
has a pass kept at the commit being merged: one kept at an earlier
commit of the same change ran another tree, and doesn't count. A test
named to run whole is passed by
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

A test main's quarantine list names
whole is said and not held; one it names subtests of is held as any
other. Built alone it keeps no whole pass while those fail;
`changed-checks --build` at the clean tree builds it whole, excuses a
failure in those alone as the net does, and keeps its pass. That run
builds every VM test the change moved and keeps a pass only when all of
it passes; one nix-offload replayed onto a main a lent builder keeps is
kept under the replay's commit, which `ready` doesn't read.

Neither record is signed: they keep a lane from forgetting a test, not
from lying about one.

## Review Rounds and Drafts

When no review round read the head, it says so and lets it merge on its green
gate all the same, the round running beside it. A finding marked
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
counts only when its base was given as a commit.

## Pins

Only when no round read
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
file (source is read more narrowly, below), a line that sets a fetch's
pin (`url`, `urls`, `rev`, `tag`,
`hash`, `sha256`, `sha512`, `checksum`, `integrity`, `resolved` or a
name ending in `Hash`), renames
read as a removal and an addition and every file as text; one touching a
flake.nix, a flake.lock or a Cargo.lock at any depth, whose pins need
no such line; one whose change git can't read; and
one changing a file of merge-net's that judges this: `gits.rs`, or under
`earlier/` its `critical.rs`, `patch.rs`, `pins.rs`, `same.rs`, `seen.rs`
or `under.rs`.

Source is a file whose name ends `.rs`, `.qml`, `.js`, `.mjs`, `.ts` or
`.py`. A line of one sets a pin only where it holds the word `fetch`
too, as a Nix expression a program hands to nix does: on 9 December a
stand-in's JSON answer in a Rust test, a string with a `url` in it, held
its head for a round with no outside code in it to read.

What that leaves unread before a merge is known and kept. In source, a
hash or a flake's input written with no fetcher named on its line, a
fetcher's arguments a line apart from its name, and a file of one of
these endings that Nix itself evaluates each go on with no round first.
The council beside the merge reads them, as it reads what a program
fetches when it runs, which this gate never read. A line of source that
holds the word for another reason, `fetched` or a function of that
name, still waits. Today the word reads only merge-net's own test data,
so whether it stays is weighed at the judge's next change.

A head that meets main at more than one commit, as one stacked on a change
that landed after the head took main in, is judged by what it lands: main
against the merge. Git reads its change from whichever of those commits it
likes and a round from one of them, and from the wrong one a pin the head
kept over main's shows as no change at all. Where what it lands pins
outside code, or changes a file that judges this, it is told to take main
in, whether or not a round read it: a merge of main leaves it meeting main
at that commit alone, where it waits for a round as any head that pins.
The merge is the plain one, whatever the tree's attributes or the asker's
config say of how a file merges, since that is the merge that lands.
One that lands nothing of the kind goes on as any head, though its change
read from one of them holds a pin main already has.

It passes, too, when the head
is a clean rebase of a commit one read, by the same patch id taken with
its context lines and whitespace, so a block moved within its file is
another change. A round over a range of commits stands for its head only
when the range starts on main, at a commit that held each file the head
pins or judges by as main did where the head left it or as main does
now (one git reads as another file renamed, only where both names stood there as where
the head left main), or its diff is the
head's whole change against main, as from a stacked parent since squashed into main, so one
over the newest commit alone doesn't. A stack round's witness counts too
when its diff from the witness below it in that round is the head's
change against main, as for an upper change rebased once the lower
landed; a squash or a reworded subject asks
for a round again.

A head that added commits past one a round read in full isn't that commit's
patch. Where it would wait for a round, the newest such commit under it
that a round kept on this machine read counts all the same when each file
the head's change pins or judges by merges as that round read it: the file
is at the head as it is at that commit, and was on main under the head as
it was under that commit. What the head pins was then read, and what else
it adds merges as any change of ours does, on its green gate with its
round beside it. A head that took main in and put a lock back as the
commit read had it waits, since merging it undoes main's move unread; so
does one whose commit read meets main at more than one commit, where which
file main moved can't be told. A round that left a critical finding nobody decided,
or whose record can't be read, stands in for nothing, and neither does one
only a mirror holds, since a mirror carries no findings.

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
head that shares files with what main moved has the checks its pass
named built again at the merge, by `ready` itself; where that can't be
done it takes main in, and on the head that makes `ready` starts the run
again itself. `ready` makes that merge too, in a tree at the head asked
of, on a branch of its own, asked from its top, with nothing uncommitted
or half merged and no run speaking for that head, where git merges main
with no clash and over no file that isn't committed, and says the head it
made and the push left to its writer; any other tree is left as it is
and its writer told to take main in, and so is lock-follows' clone. Until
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
merge then left stale has `ready` build again what that pass named, at
the merge.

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
up to four tests that run long go on behind their rounds. So a machine
sizing against a limit allows the most the net may run at once, which is
24 at three, 44 at six, 92 at twelve, 202 at 24, 218 at 32 and 250 at 48,
under the 256 callers a sandbox's door to the nix store takes. The net
reads the count as it starts and says it, with that
most, in its log, and `merge-net status` says the count after. A count the
net can't keep doesn't stop it: one under 3 runs three, which is more than
was said, since a count never means none (the `pause` file below stops a
net); one over 48 runs 48; what is no number runs three; and a count set
to nothing runs twelve. The log and status say which and why. A switch
leaves a running net be, so a changed count takes a restart of the unit,
which loses the runs under way; the round starts again.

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

## What Holds Nothing

A test that failed before that merge too, or
that didn't exist before it, as when a split moves a failing case under a
new name, is a finding for its owner, and nothing is held. So is one
that fails after a merge that didn't change it, since something outside the
code broke it. So is one that passes at main's newest head, since a fix
forward has landed: the net asks beside the search's first step, stops the
search if it was, and asks again before it holds, running nothing at a head
that builds the test unchanged.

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

## Stalls and Runs That Ran Nothing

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

## Rounds, Long Tests and the Quick Look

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

[1]: testing.md
