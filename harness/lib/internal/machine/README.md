# Machine

This machine: its name, the realm a session on it lives in, when it
booted, and whether it has room for heavy work now.

## Files

- **`booted.ts`**: when the machine booted, which bounds what is
  still under way: the kernel's `btime` where there is a `/proc`, and
  on a Mac its `kern.boottime`, asked of Apple's own `sysctl`.
- **`machine.ts`**: this machine's name as its realm's other
  machines say it, its hostname's short form, and what may be one;
  and each name it reads for itself apart, the one a machine made for
  the mycelium keeps for its node among them, for a reader that must
  tell its node's name from a hostname.
- **`node.ts`**: this machine's node asked through `mycelium`: one
  run of it, and the machines it lists.
- **`room.ts`**: whether the machine has room now, read from its
  pressure and memory counts: for a council's round, all three bars,
  its CPU read from the agents' and Joel's slices where they can be;
  for a hosted conversation's roll, the machine's CPU alone.
- **`realm.ts`**: which realm a session lives in, set by
  `MYCELIUM_REALM` as it starts, and where that realm keeps its own
  beside the machine's home realm.

## Numbers

The clocks and bounds a boot is judged by, each said in source by
the name beside it: the first two in `booted.ts`, the third in
`../boot-token.ts`, whose ask of `sysctl` it bounds too, the fourth
in `../boot-token.ts` and the last two in
`../session/park-marker.ts`.

| Name                    | Number | What it bounds                                        |
| ----------------------- | ------ | ----------------------------------------------------- |
| `CLOCK_STEP_MS`         | 1 s    | A move of the wall clock that reads the boot again    |
| `BOOT_TIME_AGAIN_MS`    | 30 s   | A Mac's boot time that didn't read is let be this long |
| `BOOT_TOKEN_TIMEOUT_MS` | 3 s    | How long one ask of `sysctl` may hold its caller      |
| `BOOT_TOKEN_AGAIN_MS`   | 30 s   | A boot token that didn't read is let be this long     |
| `MARKERS_REMEMBERED`    | 4,096  | The park markers whose token a process remembers      |
| `MARKER_BYTES`          | 64 KiB | The most of a marker's file read; a longer one is none |

A boot's time is the wall clock less the time since boot, on Linux
and on a Mac alike, so a clock stepped forward moves it later by the
step. Whatever this boot wrote less than the step after it began then
reads as an earlier boot's, to whoever judges it by its time.

A park marker is not judged so. It names the boot it was made in by
the boot's token (`../boot-token.ts`: Linux's `boot_id`, a Mac's
`kern.bootsessionuuid`), which the kernel mints once as it boots and
no clock moves, and a marker that names one is judged by it alone
(`../session/park-marker.ts`). So to a reader on this harness a
stepped clock ends no park made since 16 December 2026, however far
it steps.

A pi or a host still running an older harness reads no `boot`. Until
every one on the machine has started again on this one, a stepped
clock still has such a pi's start clear a token-named marker by its
file's time, and such a host stop waking it: the park is as safe as
the oldest harness running beside it.

The time still judges a marker that names no token: one made before
that day, one made by a pi still running an older harness, and one
made while the token couldn't be read. For such a marker written
less than a step after the boot began, no message wakes its session
from that read on, and the next session to start removes the marker,
though the session is parked and its holder runs: it waits until its
person opens its window. That is known wrong, of the step's own
size, for those markers alone, and ends as each such session next
parks. The clearing's line names the boot it judged by, token and
time, so a time later than the machine's real boot shows there, and
beside each session the other boot's token its marker named, so a
token that moved under live parks shows there too
(`extensions/park-workflow/outlived.ts`).

The time rule doesn't go with the last marker made before that day.
A marker made while the token can't be read names none, which on a
machine that offers no token is every marker for good, and an awake
note names no boot at all: both are judged by time.

Every reader of a marker's boot, and what it judges by:

| Reader                                                          | Judges by                    |
| --------------------------------------------------------------- | ---------------------------- |
| Parking's own (`isParked`, `readParked`, `parkedWithQuest`)     | Token, else time             |
| A start's clearing (`clearOutlivedParks`)                       | Token, else time             |
| A holder's own clear (`clearParkedNaming`)                      | Token, else time             |
| The mesh's liveness and its wakes, through `isParked`           | Token, else time             |
| A host's hold (`../session/host-holds.ts`)                      | Token, else time             |
| A carry's look (`../carry/log-in-use.ts`)                       | Token, else time             |
| A sweep's aged parks (`../../core/work/busy-among.ts`)          | Token, else time             |
| Its left folders (`extensions/work-integration/tree-taken.ts`)  | Token, else time             |
| A log-out's spare (`../session-ending/here.ts`)                 | Token, else time; known only |
| A host's rest at its start (`host/engine/given-up.ts`)          | Token, else time; known only |
| The node's wake (`mycelium/src/wake.rs`), outside the harness   | Token, else time             |
| The disk guard (`modules/disk-guard/src/parks.rs`), outside it  | Token on Linux, else time    |

"Known only" readers take a marker only where what judges it reads
now: a marker naming a token while this boot's can't be read, or
naming none where the machine won't say when it booted, spares no
session a log-out and rests no conversation. A host that starts
resumes such a conversation and says why once in its log; one it
rests after giving its child up has the marker written again, naming
the boot it is rested in. The others let such a marker stand, since
nothing can be judged by it. A marker that a fault of the moment
keeps from being read, as in a process out of file handles, is of a
boot untold for that one ask, and nothing is remembered of the read.

What a marker says beside its boot is read whole (`markerRead`), and
a fault of the moment there is thrown to whoever would act on a park
that is none. A host's rest writes nothing over such a marker and
says why (`host/engine/given-up.ts`), and a sweep keeps each folder
it made again while one is unread
(`extensions/work-integration/tree-taken.ts`). `readParked` answers
no marker for it, and its readers miss by it for that one ask: a
wake isn't asked (`askWake`), a holder's clear clears nothing and
says none stood (`clearParkedNaming`), a hold reads as kept for
resume, a steer finds no address, a line says less, and a sweep
keeps an aged park's folder. A marker set aside that reads so is put
back (`markerIn`).

The two outside the harness read the same file and its `boot`, so a
stepped clock hides from neither a park whose marker names one.

The node's wake holds a marker that names a boot to this boot's id
alone, and lets one stand while it can't read that id, since nothing
can judge it then, as the readers above that aren't "known only"
do. One that names none is this boot's where written since the boot
began, and where the node can't say when that was. A marker that a
fault of the moment keeps it from reading wakes nobody for that
message, and the node's log says how many were left so and the
fault, so a wake that may have been missed is counted. Its faults of
the moment are a third copy of the six in `../files/errno.ts`, held
by a case of the node's alone: that file names the guard's copy and
not this one.

The disk guard, on Linux, holds a marker that names a boot to the
kernel's `boot_id`, and one that names none to its file's time. It
holds a parked session whose marker names a boot while its own token
won't read, and one whose marker a fault of the moment keeps it from
opening, counting each among the markers that told less. Its faults
of the moment are a copy of the six in `../files/errno.ts`, pinned
on both sides. Every marker ends a week awake after its writing. On
a Mac the guard asks for no token, and the week alone ends a park
there, since a Mac's boot is its clock's zero.

What else a boot's time is read for is no park marker's boot: the
day a parked session keeps its trees past a boot
(`../quest/sessions/loaded.ts`), whether an awake note
(`../session/park.ts`), a host's list or the restore record is an
earlier boot's, and what `booted.ts` itself names.

Three things about a Mac are not known. Whether its wake from sleep
moves `kern.boottime` by more than the clock's own correction, and
whether it leaves `kern.bootsessionuuid` as it was: the one Mac
read, twice on 16 December 2026, gave one token both times and had
not slept since it booted (`kern.sleeptime` and `kern.waketime` both
zero). A token that changed at a wake would end every park made
before the lid closed, as a boot time moved by the sleep would.
Whether a wake reads as a stepped clock here, which asks `sysctl`
once more in each process and costs no more than that. And whether
the node, which reads the boot once for its whole life
(`mycelium/src/node/standing.rs`), and this, which reads it again
after a step, then judge one tokenless marker differently until the
node starts again.
