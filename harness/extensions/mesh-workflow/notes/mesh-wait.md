# `mesh_wait`

`mesh_wait`: say that this session's hypha has something
waiting on the person that only they can do, or with `done`
that it no longer waits. Its words say a message saved
as a draft for them to send, in Slack, mail or any other tool, is
no row: it is said once in the reply, with that nothing was sent.
Its words end by saying a row is not laid to hold back a review
they asked for.
Both are taught and not refused, since
telling such a row from one they need is a reading of prose.
It is kept in
`~/.local/state/mission/waiting/<ADDRESS>.json` (version 2), the
file the launcher's Needs You reads, so it outlives the session.
On a worker machine no launcher reads that file, so an item reaches
the person only by the line its session sends the steward above its
hypha. Its answer there says which: that the steward was told, or,
where none was told of the item as it stands (no steward, one that
stopped the session, words changed since), that it reached nobody,
naming `show_person` with its choices in one look (13 December: two
items lay six hours on such a machine, each answered as shown).
It is no want in presence, since the session carries on and is
still free to answer its peers. Every item
says how it will be known done (`doneWhen`: a check, a signal
such as `boot` or `switch`, or `by: person`), and may say
what it waits for first (`readyWhen`). The daemon stops a check
after 90 seconds, and runs none for an owner whose `sandbox` is
`strict`, since it runs checks as the person. A session runs that
check itself, and every check of its own where no daemon keeps the
folder below: as one of its own commands, in its own fence, as it
starts, as each run ends, and between those on its settle clock,
after a minute and doubling to ten while the check fails. It runs
only a check it wrote itself, in the fence it wrote it in, and only
while it runs: a check under way ends with its session, and an item
another session takes up is judged once that session says it again.
A check starts in the session's shell and environment, without what
pi's bash tool adds (pi's own programs on `PATH`, the settings'
shell and command prefix). A check
written inside a fence is run only by a session fenced itself, and
sees what its fence shows and no more, so one that waits for a
thing to go away can pass at once; taken up by a session that is
not fenced, it waits until it is said again or the person says it
is done. No hook a command of the agent's meets reads a check. A
sign-in signal is refused until something writes
`~/.local/state/mission/signins/<service>`. The desktop's daemon
writes what it found in `~/.local/state/mission/verdicts.json`,
and in `verdicts.json` in a folder it alone writes,
`~/.local/state/mission/verdicts`, which the fence keeps
read-only. A session reads the folder's file alone, and never the
file beside it, since a fenced command can write that one; under a
daemon that keeps no such folder no signal clears an item. It
applies what it read as it starts and as each run ends, so an item
clears itself. Sealing a hypha removes its file. An item
needs its why and its steps, since it opens in a drawer of its
own rather than in the session (Joel, 8 November: "I have no
clue what to act on or even how"). It carries `said`, the
number of its saying, and its session's presence says
it with its other items (`toDos` in [presence.md](presence.md)),
so a launcher on another machine can list it. An answer
from away that names it (`to-do:QUEST:ID`, with the number of
its saying) settles it on `done` or marks it ready on `ready`:
the person's, from a launcher there, or that machine's own
finding, said by its `to-do` program. It goes to the inbox of
the address of the session that raised the item, not its
hypha's. One that names an earlier saying, another hypha or
another session's item changes nothing: its window says so,
the person's list is told the answer was lost, and what waits
is said again as it now reads. One that can't be written down
is told the same way, as still waiting. A machine's finding is
taken only for what the item says a machine can know (a check
or a signal); what waits on the person's word is his to settle.
The person's answer may also be `cleared`: they took the item
off their list without doing it (`peer/to-do-cleared.ts`). It settles
nothing and grants nothing, at whichever saying, and the
session is told so in words, and that the item returns to
their list only if it asks something new; `uncleared` tells it
that the clear stands no longer. Both are told for an item
nothing here holds too, and neither is taken from a machine.
On a worker machine a signal no machine would hear for the item
keeps nothing: a file, a device or a sign-in, which only a
daemon there could hear, and a boot or switch that names no
machine, since the person's own machine judges one only for an
item that names it. The name is not checked: one that names no
machine with a launcher, or the worker machine itself, is kept
and never judged. A switch to a commit is kept there and heard
by the item's own session, in the looks it judges its checks
in: its node says the commit each machine the person works at
is built from, and the commit's host, asked through `gh`,
which repository holds the commit and whether that build is
the commit or ahead of it. An item that names a machine is
held to that machine, and one that names none is heard once
any of them is built so; where no node or host answers it
waits, and it is heard by nothing once its session has ended,
until the session that takes it up says it again. It carries
`checkedAt`, when
it was last found still true (said again, or found ready by the
daemon), and its `owner.state` is `ended` once the session that
raised it ends for good, not parks, until that session starts
again. A session running on the hypha takes up what an ended
session left, and what names no owner, as it starts and every
minute after, so Needs You sends the person to one that runs;
an item another running session raised stays that session's.

An item waits since `raisedAt`, and said again under its own name
it keeps that. One that says again an ask another session raised,
under a name of its own, names that item with `saysAgain` (its id,
or its hypha's id, a colon and its id) and waits since that one was
first raised
(`harness/extensions/mesh-workflow/tools/wait-first-raised.ts`):
the named item's own time where it waits on a file of this
machine, where a `firstRaisedAt` earlier than it is refused, and otherwise the time
`firstRaisedAt` says, which is the session's word, held only to
being a time that has come, and said back as that. Only a new item
takes it: one that stands already keeps the time it bore, since the
person's word on it at their side holds only while that time does,
and keeps `saysAgain` beside it, and its session is told so. Known
wrongs: such an item's age reads later than its ask's first raising
until it is settled and raised anew; nothing checks that the two
are one ask.

An item whose session was carried to another machine is taken off
this machine's file once the carry's done file names it at its
saying or a later one and a presence of that session written since
the carry is heard from another machine
(`harness/extensions/mesh-workflow/peer/waits-swept.ts`).
Only an item of the hypha the carry was for goes so, among the
sixteen a presence says: any other is said by no presence where it
lands, so its copy stays here. It is moved, never deleted: each item
is written first, exactly as it stood, to a file under
`waiting-set-aside` in the harness's own state
(`mesh-workflow/waiting-set-aside`, which a fence keeps read-only),
with why it went, and where that can't be written the item stays and
the sweep's mark says why. Nothing puts a set-aside file back by
itself; its items are put back by adding them to the hypha's file,
not by copying the file over it, which would drop what was raised
since. Known wrong: an arrival that kept nothing of an item, as an
older harness's does, leaves it on no list once its copy is set
aside, until its session says it again.
