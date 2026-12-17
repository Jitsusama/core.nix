# Priority

The machine's job queue that the priority workflow wires:
what a heavy command is, whose turn comes next, what the machine can
take, and how a turn is waited for, run and recorded.

Many entries because each part of the queue changes for its own
reason: the readings of the machine (`room.ts`, `room-darwin.ts`,
`uplink.ts`, `call.ts`), the turn rules (`next-turn.ts`, `bounds.ts`),
the order walks of a heavy checkout's objects wait in, by the class
its push gate ranks them (`walk-order.ts`, `push-class.ts`), which
walks wait in that gate's own line and so hold no place
(`gate-line.ts`), what
a command tells the queue through a variable its step sees
(`step-variable.ts`),
which steps walk a heavy checkout's objects, by the folder each runs
in (`walk-steps.ts`), what kind of walk each is (`heavy-walks.ts`), the
word such a walk is queued under and the word that follows it, which
every reader of the queue's records takes as the same kind
(`walk-kind.ts`),
which are heavy builds the person's machine sends away
(`builds-away.ts`), which machine that is, which projects' runs are
timed and which builders and checkouts are heavy, as its config tells
them (`told-workplace.ts`), the patterns a command is read by for
what it tells (`told.ts`), what the queue knew of one place before a config could
tell it, read for a key a machine's config doesn't tell yet
(`told-before.ts`), how `hypha config` says the two lists
(`heavy-said.ts`), and which build a dev environment, word by
word (`dev-envs.ts`), each read past the wrappers that run a later
word (`wrapped-program.ts`) and bwrap by its mounts (`bwrap-folder.ts`),
from the programs a step runs
(`programs-run.ts`) and the commands a shell is given as one quoted
word (`shell-bodies.ts`), which steps run a VM on this machine, each
read alone (`vm-here.ts`),
when a job is due to start (`due-to-start.ts`), the cores its heavy
step says it will use (`cores-said.ts`), the run a full machine
turns away (`turned-away.ts`), the machine a sender says it
handed a run to (`sent-to.ts`), what its waiter is
told once it is late (`late.ts`), the folder and its
record (`folder.ts`, `queue-record.ts`), the copy of it a machine asks
for (`record-copy.ts`), and the shell's side of a
turn (`turn.ts`, `clock.ts`, `queued-exec.ts`). The readings are the
first to move to a folder of their own once one more joins them.
