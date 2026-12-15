# The Program That Empties a Machine

Moves the sessions of one machine made for agents onto another, one at a
time, by the node's own carry, so the machine left holds none and whatever
stops machines may stop it. It runs on the machine that made both, in the
person's login or a unit of theirs, and asks the first `mycelium` on its
path.

| File            | What it holds                                            |
| --------------- | -------------------------------------------------------- |
| `a-machine.sh`  | the program: what it is asked, the order it asks in and  |
|                 | where it stops; it reads the three parts below from its  |
|                 | own folder, and ends 69 naming one it can't read         |
| `judges.sh`     | its part that says which machine is fit and which        |
|                 | session is asked, from the node's lists                  |
| `reads-back.sh` | its part that reads one carry back: where the session    |
|                 | stands, what it says of its carry, its arrival's file,   |
|                 | and what it keeps of the paths that file says stayed     |
| `ends.sh`       | its part that counts what a run did and says its last    |
|                 | lines                                                    |
| `checks.nix`    | the check that runs the program's cases                  |
| `package.nix`   | the program built as a command, with what it runs        |

`../tests/empties-a-machine.sh` holds the program to how a session is
moved, `../tests/empties-a-machine-asks.sh` to whom it asks and where it
lands them, `../tests/empties-a-machine-arrives.sh` to what it makes of an
arrival under way, `../tests/empties-a-machine-brings.sh` to what it says a
carry brought of a session's scratch,
`../tests/empties-a-machine-keeps.sh` to what it keeps of what stayed and
says of letting the machine go and
`../tests/empties-a-machine-again.sh` to how it goes round its sessions
again, each on
`../tests/empties-a-machine-kit.sh` with a stand-in `mycelium`,
`../tests/a-node-an-emptying-asks.sh`, and
`../callers.nix` holds each call it makes to what the locked program takes.
No machine's configuration takes the command: whoever runs it builds
`package.nix` or runs `a-machine.sh` from this folder, taken whole.

## What It Asks, and of Whom

For each session, in turn: `mycelium share QUEST --to MACHINE
--for-a-session --wait` gives the quest to the landing machine, `mycelium
carry QUEST --to MACHINE --why WORDS` asks the carry, which costs the
session no turn, and `mycelium sessions -o json` is read each second for
two minutes, then each five seconds,
until the session stands on the landing machine and on no other. Where a
folder of arrivals is named, the arrival's file must say it came whole, in a
file written since the carry was asked. The landing machine writes that file
as the arrival starts too, saying only that it is under way (`arriving`),
and the session stands there only once its arrival ended. So a session
whose file says it is under way is waited for an hour from its asking where
`--within` is shorter, said once; one whose file then says it didn't come
whole is waited for no longer; and one still under way at the hour stops
the run at 1, said as still arriving and not as a carry that failed. What
the file says of the quest's scratch (`scratch`) is said under the move:
the files and bytes that came, and each path that stayed on the machine
left with its why, as one that may be needed or one that stays by design,
sixteen said at the most and the rest counted. A scratch the file says
wasn't laid where
the session landed, or says in a way that doesn't read, stops the run at 1
as a carry not read back does; a file that says nothing of a scratch is
said so, and the move stands. Only then is the next asked. Its
last lines count the sessions moved, those read back whole by an arrival's
file apart from those read back by the list alone, how many of those it
was to move it asked a carry of, how many of them refused it themselves, of
how many the node refused it and how many it didn't ask, and of those read
back by a file how many brought their scratch, of how many the file
says nothing of one, and how many paths stayed on the machine left, so
that every session moved isn't read as nothing of theirs left there. A
list of the node's that can't be read, or that it answers with no list
in it, ends the run at 69, and the count is said there too.

## What Bars a Release

Whether the machine left may be let go is said by what stayed on it, never
by its disk. Each path of a session's scratch that stayed and may be needed
is kept as a row of `stayed-needed.tsv` under the state folder: when, the
machine left, the session's address, its quest, the path and why, a tab
between. A release is decided from that file, runs later.

- **A path may be needed unless its arrival says it isn't.** An entry of
  `scratch.stayed`, or of `scratch.packed.stayed`, which the packing left
  out of the archive, stays by design only where it says `needed: false`;
  it is said so and kept as no row. Sixty-four entries are read of one
  arrival, the laying's first.
- **The arrival's own count is the one kept.** `scratch.stayedNeeded`, where
  it is a whole number no smaller than the entries read as needed, is how
  many rows' worth is kept: what it counts past those named is one row
  saying how many aren't named. Where the arrival says no count, every path
  it leaves unnamed (`more`) may be needed; where it says one that doesn't
  read, every path it names may be too, whatever each says.
- **A scratch no file says came is kept whole**, as one row whose path is
  `all of it`: that of a session asked and not read back whole, one whose
  file says the scratch wasn't laid and names nothing left, or says it in a
  way that doesn't read, one whose file says nothing of a scratch, and one
  moved with no folder of arrivals named. The last two are not told what
  stayed, and their rows' why begins `not told:`: a file with no word of a
  scratch is what an older harness writes, and what a session with no
  scratch to bring leaves too, so it is read as neither. A whole scratch
  is no path, and is counted apart from the paths.
- **A why it writes opens with a word of its own.** `stayed:` before what
  an arrival's file or this program says of a path, `not told:` where
  nothing says what stayed. A path's why is a session's words, and so can
  never open a row as one that ends another does.
- **A row stands until a later row ends it.** Whoever lays the path
  elsewhere, or holds the session and says it isn't needed, appends a row
  of the same machine, address and path whose why begins `laid:` and says
  by what road, or `not needed:` and says who said so. A machine is free of
  the file once each of its rows has such a row after it. This program
  appends rows that say a path stayed and no others.
- **The run's end says which it is.** `MACHINE is not to be released: N
  paths that may be needed and all of M sessions' scratch stayed there, of`
  and the sessions, four named at the most, where this run kept a row, a
  count of none left out; under it, `MACHINE goes once a later row of
  stayed-needed.tsv says each was laid elsewhere or isn't needed`. Where it
  moved a session and kept no row: `nothing that may be needed stayed on
  MACHINE of the sessions this run moved`. It reads no earlier run's rows.
- **A file with no place for a session's rows asks no session more.** The
  file holds 4,096 rows at the most and a session may add 65, so before
  each asking a file of more than 4,031 rows ends the run at 69, the
  session said left; the rows that ended are cut from it by hand.

## What It Never Does

- **It forces nothing.** A session in a turn, one that has a command out
  its harness doesn't say it lays again where the session arrives (an entry
  of `presence.waits` with no `laidAgain: true`), one a terminal is joined
  to, one the person spoke to inside a day, one whose presence the list
  doesn't hold, one with no quest and one whose quest has a second session,
  on the machine or on another, is passed over with a line saying why. A
  lease a session holds is in no list: its carry is refused by the session
  itself, and nothing moves.
- **It moves no session with something standing to the person.** One
  whose presence lists a question, an approval or a block for them
  (an entry of `presence.wanting` with `forPerson: true` and that `kind`)
  is passed over, named or not, and no word asks past it: a carry is not
  held to bring it across as the one it was, so they would be rung for it
  a second time. A `wanting` that is no list, or holds what is no object,
  is passed over as one that can't be read.
- **It judges each session three times.** From the list the run first
  reads, from a list read just before the session's own asking, since a
  carry takes minutes and a session may take up work, or the person sit down
  at it, while the ones before it move, and from a list read once its quest
  was given, which may take two minutes. A session passed over at the third
  leaves its quest given to the landing machine.
- **Asked for every session, it moves none the person may have spoken to
  inside a day.** When they spoke is a presence's own word, which only a
  newer build says, so `--all` passes over a session they wrote in that
  says no time; `--only` still moves one it names.
- **Named a file of whom the person typed to, it reads that alone.**
  `--typed-to FILE` names a file whose first line is the second it was
  read from the person's keys, a time in UTC, and whose every line after
  is an address they typed to inside the day. A session it names is passed
  over, in any case of its letters; one it doesn't name is asked whatever
  its presence says of when it was spoken to, since that word is its
  harness's reading and not their keys. A file that can't be read, opens
  with no such time, was read in a time to come or over six hours ago, or
  holds a line that is no address ends the run at 64 with nothing asked,
  dry or not, so a broken file never reads as their typing to nobody. The
  run's second line says the file, its time and whom it names.
- **It goes round its sessions again, a minute apart.** A session in a
  turn or with a command out is not cut: it is passed over, or refuses the
  carry itself, and a minute may free it. So where a time round leaves
  such a session, or one the node refused for the turn it keeps or as one
  it hadn't heard was given, the run reads the list again a minute after
  that time round began and judges every session anew, for `--again`
  seconds from its start, 1800 unless said, and thirty times at the most.
  A session passed over for any other why keeps no run going, and one
  moved is on the machine left no more. It says a session's why once, and
  again only where it changed. Its last lines count a session asked more
  than once as one, by how its last asking ended, and say how often it
  went round and how many carries it asked. `--again` under 60 asks each
  session once.
- **It asks no session past thirty times in thirty minutes**, by the
  askings it keeps in its state folder; a later run asks one passed over.
- **It asks a carry again for one refusal only.** The machine left may hear
  that the landing machine was given the quest a moment after that machine
  holds it, and a node that doesn't take its maker's asking for that word
  refuses the carry until it has, its session told nothing. That refusal,
  naming the machine and the quest asked, is asked again each two seconds,
  sixteen at the most, as one asking of the session; any other ends that
  session's asking at once, said whole.
- **It leaves at most one carry in doubt.** A carry not read back whole
  stops the run, which says which session and ends 1. At that bound it says
  what the session says of its carry (`presence.carry`), where it says it
  waits to begin or is under way.
- **It waits for no session that says it refused.** A session that says in
  its presence that it refused the carry asked of it (`carry.state` is
  `refused`, of the landing machine, in words it didn't say before the
  asking) is passed over at the look that reads it, with its own why, and
  the next is asked: the node lets the two machines go as it hears that
  word. A refusal stops no run, however many refuse: a session that holds
  work it won't leave is ordinary, each run asks its sessions in one order,
  and a run that stopped at a count would stop at the same sessions each
  time and never reach those after them. A session is asked once a time
  round, and thirty times in thirty minutes at the most by every run of
  one state folder.
- **It stops short for a turn the node keeps.** The node keeps the turn of
  two machines for a carry it never sees end, an hour at the most, and
  refuses the next between them. A carry it refuses so ends that time
  round: it gives and asks nothing more in it, says each session not asked
  and when to ask again, and asks them as it next goes round. Where the
  last time round ends so, the run ends 75. A dry run reads no turn, so it
  may say it would ask a carry the node would refuse.
- **It takes neither machine on trust.** Both must be ready and say
  `arrives_fenced`, and the landing one must carry no taint whose effect is
  `never`, say that a carry onto it lays a session's trees and lack nothing
  a session needs, read again before each session. What a carry onto it
  takes is its own line, `declared.carry_takes` in the list of machines,
  held to what a session's carry holds it to: an object of 400 characters
  or fewer whose `takes` is the number 1 and whose `roomTrees` is `true`.
  The program can't tell which session holds a tree, so a machine that
  doesn't say so is refused for every session; and the list is the word of
  the machine it runs on, so a machine that has just said it is refused
  until that machine has heard it.
- **It stops, ends and unmarks no machine, and looks at no tree.** A tree
  of no living session may hold work that was never pushed, so a machine it
  emptied of sessions is not thereby safe to delete.

## What It Leaves to Others

It chooses neither machine: both are named to it. It makes no unit and no
timer, and nothing in core runs it. It moves a quest's sessions only where
the quest has one, since the node carries a quest's one session. It reads
no session's sense, and brings nothing a carry doesn't: a folder outside a
held tree, a session's temporary folder and its running commands stay
behind. An arrival's file is written on the landing machine by the account
every session there runs as, so it is that machine's word and no proof
against a session on it: whoever stops a machine on this program's count
takes that with it.
