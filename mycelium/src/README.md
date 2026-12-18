# The Crate's Sources: Where Things Are

One crate, one program. `lib.rs` names every module below and `main.rs`
is the `mycelium` command over them. Each file's opening comment says
what it holds; each folder that needs more than that has a `README.md`
of its own. This page says only which subject an entry belongs to, so a
reader finds the file before reading any.

## The Node and Its Socket

- `node/`: the node, one per machine and realm, and all it serves.
- `wire.rs`, `wire/`: the requests and replies of the node's local
  socket.
- `state.rs`, `state/`: what a node holds in memory for its clients.
- `idle_bounds.rs`: nine numbers the page of ending an idle cell says
  by hand, under one name for a test outside the crate.
- `record.rs`, `record/`: messages and sessions as clients read them.
- `client.rs`, `client/`: one ask of a node's socket, or a watch.
- `daemon/`: the daemon interface the launcher and pi speak.
- `served/`: files the node serves as kinds of that interface.
- `lines.rs`, `lines/`: the lines a node says in its log, through
  `said!`, and the bound on those it says of asks it refuses.
- `place.rs`, `place/`: where a node keeps things on its machine.
- `stop.rs`, `open_files.rs`, `install.rs`, `install/`: a process's
  own stop, its limit on open files, and whether it still runs the
  installed build.
- `main.rs`, `main/`: the command, and `lib.rs`: the crate's modules.

## What a Machine Is

- `facts.rs`, `facts/`: what a node measures of its machine.
- `declared.rs`, `declared/`: what the machine's configuration says of
  it.
- `guarded.rs`, `guarded/`: the networks a node guards, as its judges
  are handed them.
- `busy.rs`, `disk.rs`, `room.rs`, `room/`, `within.rs`,
  `reach.rs`, `own_health.rs`: one measured fact each.
- `itself.rs`: a node counting what it itself takes of its machine.
- `awake.rs`, `handover.rs`: a machine kept awake, and one leaving.
- `unlike.rs`, `unlike/`: what a machine refused a session because it
  runs on a worker machine, that one on a machine made for the person is
  given: the list of those differences, and the day's count of each,
  kept in a file as each is refused.
- `machines.rs`, `machines/`: the realm's machines drawn for a person.
- `builders/`: the builders a machine sends Nix builds to.
- `offer.rs`, `made.rs`: machines a provider offers, and those made.
- `flow.rs`: the one-way roads between realms.

## Where Work Goes

- `placement.rs`, `placement/`: which machine work should go to.
- `placements.rs`, `hindsight.rs`, `hindsight/`, `replay.rs`: the log
  of placements, and how well they chose.
- `balance/`: how evenly the machines carry the work.
- `kept.rs`: what a follower keeps of each reading, a line of its
  day and the latest whole, as `balance` and `vita` both do, and the
  days' files past a count of days taken away, as `vita` asks.
- `unlisted.rs`, `unlisted/`: what a provider rents against what the
  node's book names, read once an hour: the machines that run on no
  list, and those held as running that don't.
- `places.rs`: where work can begin on a machine, by name.
- `sprout.rs`, `sprout/`: one act that starts a cell on a piece of work.
- `run.rs`, `run/`: a command run on a machine for someone waiting
  on it.
- `acts.rs`, `acts/`: the commands a machine declares by name, run by
  that name, and how far apart the runs of one are held.
- `repositories.rs`: the repositories a machine declares by name,
  each with the words that lay one of its commits in a folder.
- `timings.rs`: how long each act on a session took, and each
  start and stop of a machine a node asked.
- `moves.rs`, `moves/`: the moves of the last hours, read from the
  carries' lines this machine keeps and those the machines it made
  laid for it, as one line and a line a move.

## Sessions

- `hold/`: a session's program held past the terminal it began in.
- `hosted_attach/`: a terminal joining a conversation a pi host holds.
- `rejoin.rs`, `rejoin/`: a session elsewhere joined, and joined
  again.
- `viewed.rs`: a join of a pi host's conversation told to its node.
- `carry/`: a quest and its sessions carried to another machine.
- `ahead.rs`, `ahead/`: a session's scratch sent ahead of its carry,
  a pass at a time, to the machine it will land on.
- `fork.rs`, `wake.rs`, `wake/`: a session forked, and a parked one
  woken.
- `steer.rs`, `steer/`, `words.rs`: what the person says to a session.
- `starts_of.rs`, `stop_kept.rs`: agents' starts and the person's
  stops on a worker machine.
- `claims.rs`: which trees cut for sessions are still claimed.

## Between Machines

- `link/`: two machines' stores kept as one, over any byte stream.
- `ssh.rs`, `ssh/`: what another machine's link key may run here.
- `bulk/`: a byte stream of its own between two machines, by which
  the parts of a carried session's scratch cross at any size.
- `gate/`: the one program a worker may have this machine run.
- `lend/`: a model call one machine lends another.
- `hidden.rs`: a secret handed on and never said.

## What Is Kept and Shared

- `store/`: messages, presence and leases on a machine.
- `mesh.rs`, `mesh/`: the harness mesh's records read as the node's.
- `share/`: a quest's record and scratch, the same on every machine.
- `hyphae.rs`, `forage.rs`: quests, and each cell's purpose, as read.
- `from_before.rs`: what a session is told of a node from before an
  ask of its worker socket.
- `web.rs`, `murmur/`: a quest's web, and what cells murmured into it.
- `watching.rs`: a watch of folders that hears only changes, or
  only what its maker names.
- `plain_file.rs`: a file read whole, so that no pipe standing in its
  place holds the reader, and no further than sixteen mebibytes, or
  than a shorter bound its reader gives.
- `lasting.rs`: a file synced by the name a rename gave it, so the
  name outlasts a loss of power and its folder is never synced.
- `heard.rs`, `heard/`: a word another node said, read apart from
  its record by a reader of its own: one past reading costs a record
  read from text only itself, and one of any shape that reads costs
  no reader its record. A record that keeps a word as it was said
  keeps it through this too, and each key said and read as none is
  noted for whatever reads the record whole.

## Networks and What Waits

- `networks/`: cells and the networks they join.
- `group.rs`, `listed.rs`: groups, their routes, and which a worker's
  session may hear and say to.
- `unanswered.rs`: each question and hold still waiting.
- `swarm/`, `health.rs`: the teams and the links, read in a terminal.
- `vita.rs`, `vita/`: the swarm's health as one count of the node's
  records, that count drawn for a person, each minute's kept for a
  node to serve, and a day of those counted in turn.

## Sensing

- `sense/`: what a cell asks to be told of an outside source.
- `receptor.rs`, `stimuli.rs`, `feed.rs`: the cells that bring a
  source in, what they say, and the one cell each change is fed to.
- `receptor/`: what a node counts of the cells each receptor reads
  for, which no receptor's file says.

## The Builds a Machine Runs

- `take/`: a machine taking a signed build when asked.
- `follow/`: a machine following the builds signed for it.
- `update.rs`: a machine updating itself to its configuration's main.

## For Tests Alone

- `stand_in.rs`: programs the tests stand in for, put in place whole,
  a folder short enough for the sockets a test binds beneath it, a
  shared quest's ledger as another process finds and keeps it, and a
  folder that says nothing in it was written for an hour.

## Where a New File Goes

Beside the files of its subject above, named for the one thing it
holds. A subject with several files of one concern gets a folder, and
that folder a `README.md` once its files' opening comments no longer
say enough. A new entry here joins this page in the same commit.
