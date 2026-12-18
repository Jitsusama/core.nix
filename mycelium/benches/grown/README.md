# Grown

One bench in several files: a whole node held at thousands of live
cells, to find by a run what gives way first as a realm grows. It starts
the real `mycelium node` as its own process over a home of its own,
holds stand-in cells that are real to it and call no model, plays a
recorded day's traffic to them scaled to their number, and says each
part's time and memory beside the bound a person or a cell would feel.

```sh
nix develop -c cargo bench --bench grown -- \
  --cells 500,2000,15000 --hold 3600 --out grown.json
```

With `--a-machine` the realm is spread as thousands of cells would
be: a worker's node for each machine of that many cells, every one
linked to the person's node by a way, as a cloud machine is. The cells
then speak on their worker's socket, every word between two workers
crosses the person's node, and that node holds every session. A
change of presence is then given the ten seconds a link paces one
session's by, on top of what it has on one machine. Each way puts the
build under test first on its far end's search path, since a far end
ends its link a minute in where that path names another build; the
table counts the links that ended or failed, which should be none,
and apart from them those a newer link with the same machine took
over, which lose nothing, and those the far end took over as two
workers' first dials crossed: each dial ends the other's and the pair
dials anew, which the link keeps as what a start together costs. A
pair that crosses again is counted as ended.
Where one did, or the realm could not be held at all, the end of the
person's node's log and of the first three such workers' is kept in a
folder beside `--out`, named for it and the size (`grown.15000.logs`),
since the homes are gone with the run.

```sh
nix develop -c cargo bench --bench grown -- \
  --cells 500,2000,15000 --a-machine 36 --hold 3600 --out grown.json
```

With `--beside N` each worker's node also dials the `N` workers
named next after it, the last going round to the first, as machines
made beside each other link. With one fewer than there are machines
every worker dials every other, and each pair is dialled from both
ends, as cloud machines given each other's lines are. With none the
realm is a star: a worker links the person's node alone.

A worker is given those workers as a fleet's are given each other:
as lines of a file of SSH links (`--ssh-file`), with a stand-in for
`ssh` first on its search path that runs the far worker's
`mycelium link` as a login there would. Neither then holds the other
as a worker of its own, and the later-named of a pair rests on the
other's dial once one link took the other over. No key is pinned to
a name here: the stand-in reaches a machine by its name alone.

With `--beside-by program` each is given the others as a maker is
given the machines it made (`--via`), which no machine of a fleet is
given another. Each then holds the other as a worker of its own, no
pair rests, and the two take each other's link over again and again;
a link that began again counts what it sent anew, so the workers'
bytes read low there. It is kept to read that case, and its figures
are of no fleet. The table counts takeovers from the workers' logs,
all summed; a star has none.

```sh
nix develop -c cargo bench --bench grown -- \
  --cells 500 --a-machine 36 --beside 13 --hold 600 --out grown.json
```

A realm's own cells only start and end turns. With `--passing N`,
`N` more cells come each minute for each thousand held, each on a
worker, and go a minute later, as sessions start and end: who lives
where then moves, which every link's choice of what it tells is made
by. One read of a fleet of 217 living sessions over fifteen minutes
on 16 December 2026 saw four come and none go, 1.2 a minute for
each thousand. With none, no cell comes or goes while a realm is
held.

```sh
nix develop -c cargo bench --bench grown -- \
  --cells 500 --a-machine 36 --passing 1.2 --hold 600 --out grown.json
```

With `--part N --parts FILE` it runs one part of a realm spread
over several machines, so the links between them cross a real
network and no one machine holds every node. Every part is given
the same one size, hold and file, and makes the same cells and day
from the same seeds. Worker `w` runs on part `w` modulo how many
parts there are; each part starts its own workers' nodes, holds its
own cells and does what its own cells do, at the times the day sets
from one begin. The first part alone runs the person's node and
asks the views.

```json
{
  "peers": ["run@10.0.0.1", "run@10.0.0.2"],
  "ssh": ["/usr/bin/ssh", "-i", "/run/key", "-o", "BatchMode=yes"]
}
```

`peers` names each part's machine in the parts' order, and `ssh`
the program that reaches one, by its whole path, with its words
before the peer.

A link to a worker on another part's machine is dialled as
`ssh PEER WORKER REALM`. What answers there is the one command each
part lays at `--far-link` once its nodes are started
(`far-link.sh`), which takes two words and refuses anything else: a
worker's name and the realm, for which it runs that worker's
`mycelium link`; `ready AGREED`, which it answers while this part's
workers' nodes are linked and its hold is not yet read, and refuses
where the caller was asked other cells, hold, day or workers beside;
or `begin SECOND`, which it keeps once in a file beside it. So the
key between the machines can be held to that one command
(`command="…/far-link",restrict` beside it in `authorized_keys`:
`command` alone leaves forwarding open). What a holder of the key
can then do is what a link may ask of a stand-in worker's node, and
those two words. The command answers only while the run that laid
it lives, and is taken away when its nodes stop or it ends in an
error; a run that is killed leaves the file, which answers nobody.
`--far-link` is in a folder no other account may write: the files
beside it have set names.

Each pair of workers on two machines holds one `ssh` session for as
long as the realm stands, dialled from both ends at first: with `K`
parts and `M` workers, a machine is asked for about
`(M / K) × (M − M / K)` sessions, which its `sshd` must take
(1,323 at 3,000 cells of 36 a machine over four). An `sshd` that
sheds dials as they come is dialled again, which costs start time
and none of the hold.

What such a link takes is on both machines and under no node at
its far end: there the machine's `sshd` starts the worker's
`mycelium link`. So a part says, beside what its workers' nodes'
own link processes took, how much of that was `ssh` to another
part, what the far ends of the links another part dialled took,
and what the machine's `sshd` took, each read once as the hold
ends. On a machine the run does not have alone the last two count
every login there.

The parts are started in any order and keep step by those words,
with no time set beforehand. Each part starts its workers' nodes,
waits for their links to stand and says it is ready. The first then
starts the person's node, waits for it to hold every cell and tells
every other part the second the hold begins, half a minute on and
five more seconds for each thousand cells; the others wait to be
told, and refuse a second further off than that. The day is played
from that second by each machine's own clock, so the clocks must
agree: a part that stood ready after it says by how much and is
past its bound, and each part counts the messages it heard before
another's clock says they were written. Once its hold is read a
part waits for the others' before it stops its nodes, so none
counts a link another's end took.

A part that dies leaves the others waiting: up to half an hour
where it never said ready, and for the whole hold, counting what
it lost, where it died after the begin was told.

```sh
nix develop -c cargo bench --bench grown -- \
  --cells 4000 --a-machine 36 --beside 99999 --hold 3600 \
  --part 0 --parts parts.json --far-link /run/far-link \
  --out part-0.json
```

Each part prints its own table of what ran on its machine: its
cells' watches and what they heard, its workers' nodes, its links
and its machine. A message is counted by each part for the cells it
holds, so the realm's figure is every part's together, and the realm
held a size only where every part did. `--together` reads every
part's result and says them as one: each measure with each part's
figure beside it, none summed, and the count of them together. It
refuses results that are not of one run: each says the second its
hold began, and they are one run's where that second is the same.

```sh
nix develop -c cargo bench --bench grown -- \
  --together part-0.json,part-1.json --out realm.json
```

It prints a raw table, one line a measure, with `PAST` on each measure
past its bound, and then the count: the most cells it held with every
measure inside its bound, and the measure that failed first above it.
`--out` writes the same as JSON. A measure with no bound is a figure to
read, never a pass.

It needs a large machine: a realm of 15,000 cells sends each of them
every other's presence as it opens, so run it on a cloud machine,
never a laptop. The
home is laid under `--folder`, which must be a folder no other account
may write, since a node refuses a mesh that one may.

- `main.rs`: what is asked, and one size run from the home laid to the
  node stopped.
- `home.rs`: the home a node runs over, the node as a process, and what
  it holds read from `/proc`, with what the machine's processors and
  this bench's own process took beside it.
- `spread.rs`: a realm spread over machines: a worker's node for
  each, the way from the person's node to it, what they took
  between them, and their logs kept where a link went.
- `busiest.rs`: the workers' nodes read together: what they took
  between them, and of their busiest readings which node each was
  and when it began.
- `processes.rs`: the processes of a spread realm that are no node:
  which a node started, and which the machine's `sshd` started for
  a link dialled from another part's machine.
- `parts.rs`: one realm run as parts, a part to a machine: what
  every part is given alike, when each size's hold begins, the way
  to a worker on another part's machine, and the words the parts
  keep step by.
- `far-link.sh`: the one command that answers a dial from another
  part's machine, which `parts.rs` lays with its names filled. The
  repository's check of shell scripts reads it; no test runs it.
- `merged.rs`: the results of a realm run as parts read as one,
  where they are of one run, and the count of them together.
- `crossed.rs`: what crossed the links of a spread realm while it
  was held, as each node counts what it sent (`mycelium health`):
  the bytes a second the person's own line would carry were the
  workers elsewhere and linked to it alone, and how much of what the
  person's node sent was one worker's words passed on to another.
  Each node says its links' bytes by machine, so what the workers
  sent the person's node is said apart from what they sent each
  other.
- `cells.rs`: the realm's cells: their presences, quests and the
  messages a node of that size finds as it starts.
- `passing.rs`: cells that come and go beside a spread realm's
  while it is held, as sessions start and end.
- `workers.rs`: a cell on a worker: its connection on the worker's
  socket, and what its node answered its words with.
- `day.rs`: a recorded day of the mesh as counts, and the traffic and
  presence changes played from it. `--day` takes another day's counts.
- `hearing.rs`: every cell's watch, and what each heard: how long a
  message took to reach the cells it was for, and how much the node
  sent. With `--hosted` a cell on a person's machine keeps a feed
  of sessions beside its watch, as a conversation a host holds does,
  counted apart. A cell on a person's machine asks its watch for
  messages alone, as a session by itself asks; with
  `--watches sessions` it asks for every session too, as a harness
  older than that word did, so one build measures both.
- `views.rs`: the views a person reads and the asks a routed need, the
  launcher and the terminal make, asked each minute and timed. The
  swarm's health is followed meanwhile as its service does, a count
  each minute kept for the person's node to serve, and both the count
  afresh and the one kept are held to two seconds.
- `bounds.rs`: a measure, its bound and where the bound is from, the
  table, the count and the result file. Every node of a run is on
  one machine, so a row is also held to that machine having
  processors to spare: where it had none the count says so, since
  what is past its bound there may be the machine's.

## What It Leaves Out

Every run prints its own list, since a count is only true of what was
run. Whichever shape: the harness's own work on each message, need
routing itself, receptors, shared quests, the programs that draw the
launcher, the map and the terminal, and parks, wakes and starts. Alone
on a person's machine: links and the worker socket. Spread: a network
between the machines, since every node runs on the one machine unless
the realm is run as parts, cells beside the person, and a worker's own
hold of each session. As parts: a link between two workers of one part
is still a pipe. The words
each of those asks of the node are timed where they have any; the rest
is still to add.
