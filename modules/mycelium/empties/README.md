# The Program That Empties a Machine

Moves the sessions of one machine made for agents onto another, one at a
time, by the node's own carry, so the machine left holds none and whatever
stops machines may stop it. It runs on the machine that made both, in the
person's login or a unit of theirs, and asks the first `mycelium` on its
path.

| File            | What it holds                                            |
| --------------- | -------------------------------------------------------- |
| `a-machine.sh`  | the program: what it is asked, the order it asks in and  |
|                 | where it stops; it reads the two parts below from its    |
|                 | own folder, and ends 69 naming one it can't read         |
| `judges.sh`     | its part that says which machine is fit and which        |
|                 | session is asked, from the node's lists                  |
| `reads-back.sh` | its part that reads one carry back: where the session    |
|                 | stands, what it says of its carry, its arrival's file    |
| `checks.nix`    | the check that runs the program's cases                  |
| `package.nix`   | the program built as a command, with what it runs        |

`../tests/empties-a-machine.sh` holds the program to how a session is
moved, `../tests/empties-a-machine-asks.sh` to whom it asks and where it
lands them and `../tests/empties-a-machine-brings.sh` to what it says a
carry brought of a session's scratch, each on
`../tests/empties-a-machine-kit.sh` with a stand-in `mycelium`,
`../tests/a-node-an-emptying-asks.sh`, and
`../callers.nix` holds each call it makes to what the locked program takes.
No machine's configuration takes the command: whoever runs it builds
`package.nix` or runs `a-machine.sh` from this folder, taken whole.

## What It Asks, and of Whom

For each session, in turn: `mycelium share QUEST --to MACHINE
--for-a-session --wait` gives the quest to the landing machine, `mycelium
carry QUEST --to MACHINE --why WORDS` asks the carry, which costs the
session no turn, and `mycelium sessions -o json` is read each five seconds
until the session stands on the landing machine and on no other. Where a
folder of arrivals is named, the arrival's file must say it came whole, in a
file written since the carry was asked, and what it says of the quest's
scratch (`scratch`) is said under the move: the files and bytes that came,
and each path that stayed on the machine left with its why, sixteen named
at the most and the rest counted. A scratch the file says wasn't laid where
the session landed, or says in a way that doesn't read, stops the run at 1
as a carry not read back does; a file that says nothing of a scratch is
said so, and the move stands. Only then is the next asked. Its
last lines count the sessions moved, those read back whole by an arrival's
file apart from those read back by the list alone, and of those read
back by a file how many brought their scratch, of how many the file
says nothing of one, and how many paths stayed on the machine left, so
that every session moved isn't read as nothing of theirs left there. A
list of the node's that can't be read, or that it answers with no list
in it, ends the run at 69, and the count is said there too.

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
- **It asks no session a third time inside an hour**, by the askings it
  keeps in its state folder; a later run asks one passed over.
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
  asking) is passed over at the look that reads it, with its own why. The
  node keeps the turn of the two machines for a carry it never sees end, an
  hour at the most, and refuses the next between them, so the run stops
  short there: it gives and asks nothing more, says each session not asked
  and when to ask again, and ends 75. A carry the node refuses for a turn
  it keeps stops the run short the same way. A dry run reads no turn, so
  it may say it would ask a carry the node would refuse.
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
