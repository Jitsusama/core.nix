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
table counts the links that ended or failed, which should be none.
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
between the machines, since every node runs on the one machine, cells
beside the person, and a worker's own hold of each session. The words
each of those asks of the node are timed where they have any; the rest
is still to add.
