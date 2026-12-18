# The Program That Empties a Machine

Moves the sessions of one machine made for agents onto another, four at a
time unless said, by the node's own carry, so the machine left holds none
and whatever stops machines may stop it. It runs on the machine that made
both, in the person's login or a unit of theirs, and asks the first
`mycelium` on its path. It judges the sessions of the machine left by
the word of that machine's own node, and where it has no word of them
to judge by, it judges nothing and ends 78.

| File            | What it holds                                            |
| --------------- | -------------------------------------------------------- |
| `a-machine.sh`  | the program: what it is asked, the order it asks in and  |
|                 | where it stops; it reads the eight parts below from its  |
|                 | own folder, and ends 69 naming one it can't read         |
| `judges.sh`     | its part that says which machine is fit and which        |
|                 | session is asked, from the node's lists                  |
| `reads-back.sh` | its part that reads one carry back: where the session    |
|                 | stands, what it says of its carry, its arrival's file,   |
|                 | and what it keeps of the paths that file says stayed     |
| `ends.sh`       | its part that counts what a run did, says its last lines |
|                 | and keeps the sessions another landing machine may take  |
| `carries.sh`    | its part that asks a carry and looks at those out at     |
|                 | once, each beside the others, until each came in, and at |
|                 | one refused whose order stands until it went or lapsed   |
| `a-quest.sh`    | its part that takes the sessions of one hypha as the one |
|                 | carry the node makes of them: those gathered, what is    |
|                 | said and kept of each, and a carry made in part          |
| `gives.sh`      | its part that gives a hypha to the landing machine: with |
|                 | a second's wait, then waited for beside the others where |
|                 | that machine doesn't hold it by then                     |
| `laid-late.sh`  | its part that, as a run starts, ends the rows kept of a  |
|                 | scratch its session's own pi laid since, and of a        |
|                 | session's whole log laid since where it landed           |
| `cordons.sh`    | its part that cordons the machine left before anything   |
|                 | is asked of it, lifts that where a run is called off,    |
|                 | and takes back an order that stands                      |
| `checks.nix`    | the check that runs the program's cases                  |
| `package.nix`   | the program built as a command, with what it runs        |

`../tests/empties-a-machine.sh` holds the program to how a session is
moved, `../tests/empties-a-machine-asks.sh` to whom it asks and where it
lands them, `../tests/empties-a-machine-arrives.sh` to what it makes of an
arrival under way, `../tests/empties-a-machine-brings.sh` to what it says a
carry brought of a session's scratch,
`../tests/empties-a-machine-keeps.sh` to what it keeps of what stayed and
says of letting the machine go,
`../tests/empties-a-machine-again.sh` to how it goes round its sessions
again, `../tests/empties-a-machine-at-once.sh` to how many carries it
has out at once, `../tests/empties-a-machine-together.sh` to how it
moves the sessions of one hypha together,
`../tests/empties-a-machine-refused.sh` to what it says of a carry that
failed at a step and keeps of a session the landing machine took no
more of, `../tests/empties-a-machine-laid-late.sh` to what
it makes of a scratch laid late,
`../tests/empties-a-machine-cordons.sh` to how it cordons the machine
left, `../tests/empties-a-machine-stands.sh` to what it makes of an
order that stands, `../tests/empties-a-machine-ended.sh` to what it
makes of a session whose hypha ended,
`../tests/empties-a-machine-gives.sh` to how it gives a hypha before
it asks its carry and `../tests/empties-a-machine-whole.sh` to whose
word it judges that machine's sessions by, each on
`../tests/empties-a-machine-kit.sh` with a stand-in `mycelium`,
`../tests/a-node-an-emptying-asks.sh`, and all run in turn by
`../tests/empties-a-machine-cases.sh`, and
`../callers.nix` holds each call it makes to what the locked program takes.
No machine's configuration takes the command: whoever runs it builds
`package.nix` or runs `a-machine.sh` from this folder, taken whole.

## What It Asks, and of Whom

For each session: `mycelium share QUEST --to MACHINE
--for-a-session --wait` gives the hypha to the landing machine, `mycelium
carry QUEST --to MACHINE --why WORDS --stands 1200` asks the carry, which
costs the session no turn, and `mycelium sessions -o json` is read each second for
two minutes, then each five seconds, once a look for every carry out,
until the session stands on the landing machine and on no other.
Time spent giving and asking more carries since the last look counts
toward the next look's wait, not against a new carry's own bound.
Each such read is of two lists, the answer the machine left gives of its own
sessions (`mycelium sessions --on MACHINE -o json`) first, wherever the
run judges by that machine's own word (What It Never Does). Where a
folder of arrivals is named, the arrival's file must say it came whole, in a
file written since the carry was asked. The landing machine writes that file
as the arrival starts too, saying only that it is under way (`arriving`),
and the session stands there only once its arrival ended. So a session
whose file says it is under way is waited for an hour from its asking where
`--within` is shorter, said once; one whose file then says it didn't come
whole is waited for no longer; and one still under way at the hour stops
the run at 1, said as still arriving and not as a carry that failed. When
the file says the arrival ended (`at`) is said under the move, by the
landing machine's clock, beside the move's own line, which this machine's
clock stamps as the list has the session there alone. What
the file says of the hypha's scratch (`scratch`) is said under the move:
the files and bytes that came, and each path that stayed on the machine
left with its why, as one that may be needed or one that stays by design,
sixteen said at the most and the rest counted. A scratch the file says
wasn't laid where
the session landed, or says in a way that doesn't read, stops the run at 1
as a carry not read back does; a file that says nothing of a scratch is
said so, and the move stands. So does the move of a session whose scratch
wasn't laid and whose file names that scratch's own archive
(`SESSION.scratch.tar`) among what its laying left as one that wasn't
there (`the archive isn't here`): it came on ahead of the archive, which
its own pi lays as a turn of the session next begins once it has landed,
so the run says `of ADDRESS's scratch the archive is still to land on
MACHINE`, keeps the row of it and asks the next. The row is ended by a
later run on the landing machine's own word that the archive was laid, and
by none where the archive never lands: nothing asks for it again, so the
machine left stays barred until that row is read. An archive that landed
and wasn't laid still stops the run, since no pi reads it again by itself,
and so does a scratch that went in parts. Four carries are out at once
unless said (`--at-once`, 1 to 16), each looked at beside the others, and
one more is asked only once one came in: read back, refused by its
session, or stopped at its bound.

A hypha's giving is asked with a second's wait first. One the landing
machine holds by then has its carry asked at once. One it doesn't hold
yet is waited for, two minutes, beside the others: the next hypha is
given and its carry asked meanwhile, and the carry of the one waited
for is asked as its wait ends with the hypha held. The sessions of a
gift waited for count with the carries out, so no more sessions are
given or out at once than `--at-once` says. A gift the landing machine
holds more files of as a wait ends is waited for once more, fifteen
waits at the most; one it holds no more of is passed over as a hypha
that wasn't given. A gift still waited for as the asking stops is told
to end, and its sessions are said left, not asked. A gift whose wait
was ended from outside, so that it left no answer, is passed over as a
hypha that wasn't given, and the run goes on. The answer of a gift
waited for is kept, while the run lasts, in a folder of the run's own
under the login's runtime folder (`$XDG_RUNTIME_DIR`), or under the
state folder where the login has none. The harness's fence lays that
runtime folder empty for a command it fences, where the pi that fenced
it was started with the folder named, so such a command can't write an
answer; one in no fence can. Known wrong: so can one fenced by a pi
started without that folder named; a gift waited for is asked of
`mycelium share` twice, a gift whose wait ended is taken up only at
the next look at the carries out, and one told to end may be made all
the same.

Its
last lines count the sessions moved, those read back whole by an arrival's
file apart from those read back by the list alone, how many of those it
was to move it asked a carry of, how many of them refused it themselves, of
how many the node refused it and how many it didn't ask, and of those read
back by a file how many brought their scratch, of how many the file
says nothing of one, and how many paths stayed on the machine left, so
that every session moved isn't read as nothing of theirs left there. A
session it moved that the list holds on no machine as the run closes is
said there by its address, four at the most: it was read on the landing
machine as it landed, so it ended since or the list dropped it, and the
line says that the landing machine's own record says which. A
list of the node's that can't be read, or that it answers with no list
in it, ends the run at 69, and the count is said there too.

The sessions of one hypha on the machine left go in one carry, as the
node carries them: the hypha is given once and its carry asked once,
naming them all, and each is then read back by itself, by its own
arrival's file. Each counts toward the carries out at once, and a hypha
of more sessions than that goes with no other carry out. Where the node
says it made the carry in part, those it told are read back and the
rest are asked again as the run next goes round, the ones it took
standing on the landing machine by then. A carry whose answer names an
address the run asked no carry of stops the asking, since nothing here
reads that one back.

A hypha that ended is shared no longer by the machine that asks, so its
giving ends saying so, in its answer's own word (`reason`, `ended`), and
it is given to no machine. Its session isn't passed over: the carry is
asked with no gift, which the machine left makes on its own word, and the
session is read back by the list alone and counted so, since no arrival's
file comes of a hypha shared no longer. One not read on the landing
machine stops the run at 1 as any carry not read back does. A giving that
fails for any other reason passes its session over. The machine left sends
one machine only as many hyphae on its own word as a machine takes on one
machine's, by its own record of carries, and its node refuses the carry of
one more before the session is told: that session is counted as one the
node refused and stays, until the machine is emptied to another landing
machine.

Each session that stayed so is a row of `another-landing.tsv` under the
state folder as the run closes: when, the machine left, the landing
machine, the session's address, its hypha and 240 characters of the
refusal at the most, a tab between, in the order of their addresses.
The file is one run's word, for whatever asked the run to read which
sessions to ask onto another landing machine (`--only`): it is written
whole, to a file made beside it and renamed, so it holds no more rows
than the machine left had sessions; a run that closes with no such
session takes an earlier run's file away; and a dry run leaves it as it
is. A session is a row by how its last asking ended, so one refused so
the first time round and otherwise the next is none. The run's end says
how many stay: `MACHINE carries no more to MACHINE on its own word: N
sessions stay, each a row of` and the file, `until MACHINE is emptied to
another landing machine`. The run ends 0 all the same, as for any carry
the node refused. It tells this refusal from the node's others by that
node's own words in the carry's answer: ` hyphae on its own word, its
most to one machine, ` and, after them, `: ask for another machine`.
`../tests/empties-a-machine-refused.sh` reads the refusal from
the node's source, so neither side is reworded alone. Known wrong: a
run that ends before its last lines, as one that finds no session on
the machine left or one stopped from outside, leaves an earlier run's
file where it lies, so whatever reads the file takes it away before it
asks a run.

## What Bars a Release

Whether the machine left may be let go is said by what stayed on it, never
by its disk. Each path of a session's scratch that stayed and may be needed
is kept as a row of `stayed-needed.tsv` under the state folder: when, the
machine left, the session's address, its hypha, the path and why, a tab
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
- **A hypha that ended keeps no row once its session landed.** Its end
  takes its scratch away where it ended, so none was there to stay, and a
  row a person must end would keep the machine from a release for nothing.
  Until the list has the session on the landing machine its own file on
  the machine left is the only copy: one not read there is kept whole, as
  any session not read back.
- **A why it writes opens with a word of its own.** `stayed:` before what
  an arrival's file or this program says of a path, `not told:` where
  nothing says what stayed. A path's why is a session's words, and so can
  never open a row as one that ends another does.
- **A row stands until a later row ends it.** Whoever lays the path
  elsewhere, or holds the session and says it isn't needed, appends a row
  of the same machine, address and path whose why begins `laid:` and says
  by what road, or `not needed:` and says who said so. A machine is free of
  the file once each of its rows has such a row after it. This program
  appends rows that say a path stayed, and the one kind below that ends
  one.
- **A scratch its session's pi laid since is ended as a run starts.** A
  session that came on without its scratch's archive has its own pi lay
  it once it lands, and its arrival's file then says `scratch.laid: true`
  and, beside `scratch`, `scratchLate`, the time of that laying. As each
  run starts, whichever machine it empties, every row that stands whose
  path is `all of it` or a session's archive (`SESSION.scratch.tar`), of
  any machine, has its session looked for in the node's list by the
  row's address and hypha, and that session's arrival read from the
  machine it stands on. Where the file says it came whole, that the
  scratch is laid, and a time it was laid late, the run appends a row of
  the same machine, address and path whose why is `laid: by the session's
  pi at` and that time, and says `ends the row of ADDRESS's scratch that
  stayed on MACHINE (PATH): its arrival on MACHINE says the session's pi
  laid it at TIME`. It ends nothing where the list holds no session of
  that address and hypha or holds two, where the laying is over a minute
  older than the row or yet to come, where the session arrived over a
  minute after the row was kept, which is a later carry's arrival, where
  an archive isn't that session's, and where a name it would read a file
  by is no plain name. A whole scratch whose late laying left a path that
  may be needed stays kept and is said, `leaves the row of`, since no row
  here would keep that path; the row of a file an arrival names is never
  ended here. A dry run says `would end the row of` and appends none, and
  a file that holds 4,096 rows takes none, said once. It trusts the
  arrival's word: it reads no archive back on the machine the session
  stands on, so a word written there by anything else ends the row too.
- **The row of a whole log laid since is ended the same way.** A
  session leaves with its file rolled down to what it still reads, and
  the log that file was rolled from, its whole log, follows it. Until
  that log is laid where the session landed, its arrival's file names
  the log's file (`LOG.jsonl.parent`, gzipped or not) among what stayed
  and is needed and says the same file under `parent`, so a row is kept
  of it as of any path. Once it is laid the file says `parentLaid`, the
  time, and names it among what stayed no more. As each run starts, a row that
  stands whose path is such a file is ended where its session's arrival,
  found as a scratch's is, says it came whole, names that file as its
  `parent` and says a time it was laid, held to the row as a late
  laying's is: the run appends a row whose why is `laid: beside its
  session's file on MACHINE at` and that time, and says `ends the row of
  ADDRESS's whole log that stayed on MACHINE (PATH): its arrival on
  MACHINE says it was laid there at TIME`. A dry run says `would end the row of` and
  appends none.
- **The run's end says which it is.** `MACHINE is not to be released: N
  paths that may be needed and all of M sessions' scratch stayed there, of`
  and the sessions, four named at the most, where this run kept a row, a
  count of none left out; under it, `MACHINE goes once a later row of
  stayed-needed.tsv says each was laid elsewhere or isn't needed`. Where it
  moved a session and kept no row: `nothing that may be needed stayed on
  MACHINE of the sessions this run moved`. It counts no earlier run's
  rows there.
- **A file with no place for a session's rows asks no session more.** The
  file holds 4,096 rows at the most and a session may add 65, so before
  each asking a file with no place for 65 rows of that session and 65 of
  each carry out ends the run at 69, the session said left and those out
  read back; the rows that ended are cut from it by hand.

## What It Never Does

- **It forces nothing.** A session in a turn, or with a command out, is
  asked as any other, at once: its harness lets the turn it is on end
  before it carries, eight minutes at the most, and refuses a carry that
  would lose a command of its own, so the program looks for neither. One
  a terminal is joined
  to, one whose presence the list doesn't hold, one with no hypha, one
  that ended and waits for no start and one whose hypha has a session
  on a second machine is passed over with a line saying why. A session
  that ended is no session of its hypha for that, unless it waits parked
  for its holder to start it again: a carry leaves one that ended for
  good where it lies. One on the landing machine that this program asked
  a carry of is none either: it is where the rest are going. A lease a
  session holds
  is in no list: its carry is refused by the session itself, and nothing
  moves. A carry that failed at a step is said with the line it ended on
  and that step's own words after it.
- **It moves a hypha whole or not at all, and nobody it wasn't asked
  to.** The sessions of one hypha on the machine left are judged as
  one: where one is passed over
  they all are, each with a line naming which of them and why, and
  where one of them isn't named to a run asked for some, none goes and
  the line says to name it too.
- **It moves a session with something standing to the person only onto a
  machine that lays it again.** One whose presence lists a question, an
  approval or a block for them (an entry of `presence.wanting` with
  `forPerson: true` and that `kind`), or says one as the one thing it
  wants (`presence.wants`, or `wants` in its record, of any kind), is
  asked where the landing machine's
  line of what a carry onto it takes says `"wants": true`, which is its
  harness's word that it lays again what stands to the person where the
  session arrives. Onto any other it is passed over, named or not, and no
  word asks past it: such a carry doesn't bring it across as the one it
  was, so they would be rung for it a second time. A line with no `wants`,
  or one that says it by anything but `true`, is a machine that lays none
  again. A `wanting` that is no list, or holds what is no object, is
  passed over there as one that can't be read, and so is a `wants` that
  is no object.
- **It moves no session that holds a to-do only the person can say is
  done.** One whose presence lists such a to-do (an entry of
  `presence.toDos` with `done: "person"`) is passed over, named or not,
  whatever machine it would go to, and no word asks past it: it stays
  where the to-do was raised, with the others of its hypha, so that
  machine goes on telling the person of it. One known done by a check or
  a signal keeps no session. A session whose `toDos` is no list, or holds
  what is no object, is passed over as one whose to-dos can't be read.
- **It judges each session three times.** From the list the run first
  reads, from a list read just before the session's own asking, since a
  carry takes minutes and the person may sit down at a session while the
  ones before it move, and from a list read once its hypha
  was given, which may take minutes where its gift was waited for. A
  session passed over at the third leaves its hypha given to the
  landing machine.
- **It asks last those the person spoke to, and passes over none for
  it.** A session at rest moves whether they spoke to it or not: one they
  spoke to inside a day, one whose word of when can't be read and, asked
  for every session, one they wrote in that says no time, since only a
  newer build says when, are asked after the others each time round, said
  once with which it is. One so asked waits for no carry of the others to
  come in: it is asked as soon as one more carry may be out.
- **Named a file of whom the person typed to, it reads that alone.**
  `--typed-to FILE` names a file whose first line is the second it was
  read from the person's keys, a time in UTC, and whose every line after
  is an address they typed to inside the day. A session it names is asked
  after the others, in any case of its letters; one it doesn't name is
  asked in its turn whatever its presence says of when it was spoken to,
  since that word is its harness's reading and not their keys. A file
  that can't be read, opens with no such time, was read in a time to come
  or over six hours ago, or holds a line that is no address ends the run
  at 64 with nothing asked, dry or not, so a broken file never reads as
  their typing to nobody. The run's second line says the file, its time
  and whom it names.
- **It goes round its sessions again, a minute apart.** A session that
  holds work a carry would lose refuses the carry itself, and a landing
  machine at work takes none for now; a minute may free either. So where
  a time round leaves
  such a session, or one the node refused for the turn it keeps or as one
  it hadn't heard was given, the run reads the list again a minute after
  that time round began and judges every session anew, for `--again`
  seconds from its start, 1800 unless said and at the most, so thirty
  times at the most; asked for more it ends 64 with nothing asked.
  A session passed over for any other why keeps no run going, and one
  moved is on the machine left no more. It says a session's why once, and
  again only where it changed. Its last lines count a session asked more
  than once as one, by how its last asking ended, and say how often it
  went round and how many carries it asked. `--again` under 60 asks each
  session once.
- **It asks no session past thirty times in thirty minutes**, by the
  askings it keeps in its state folder; a later run asks one passed over.
- **It asks a carry again for one refusal only.** The machine left may hear
  that the landing machine was given the hypha a moment after that machine
  holds it, and a node that doesn't take its maker's asking for that word
  refuses the carry until it has, its session told nothing. That refusal,
  naming the machine and the hypha asked, is asked again each two seconds,
  sixteen at the most, as one asking of the session; any other ends that
  session's asking at once, said whole.
- **It leaves no more carries in doubt than are out at once.** A carry
  not read back whole
  stops the asking: those still out are read back, and the run says which
  session and ends 1. At that bound it says what the session says of its
  carry (`presence.carry`), where it says it waits to begin or is under
  way.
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
- **It lets a refused order stand.** Each carry is asked with how long
  its order stands, twenty minutes (`--stands 1200`). Where the node's
  answer says until when it does (`standsUntil`), a session that refuses
  keeps the order and goes once nothing holds it, so the run asks it no
  other while the order stands, by this machine's clock from the asking:
  the carry is out no longer, another is asked in its place, and the
  session is said passed over once and looked at beside the carries out,
  and each five seconds of the minute between two times round, until it
  stands on the landing machine, read back as any carry is. While it
  still says it refused, each look judges it again from the list that
  look read, as it was judged before its asking. One it passes over now
  is said so, and the order of its hypha is taken back then: so is one
  that put a question to the person since, where the landing machine
  doesn't say it lays that again. Known wrong: one that took the order
  up is judged no more and leaves all the same. One whose time passed is
  said to have refused and is asked anew as the run next goes round. An
  order that still stands as the run ends is taken back
  (`mycelium carry QUEST --to MACHINE --withdrawn`), a hypha once, so no
  session leaves for a run that ended; what the node answered is said, and
  a taking back it refuses ends nothing, since the order lapses at its
  time. A node whose answer says no time spends its order by a refusal:
  its session is asked each time round, and nothing is taken back. The
  program asks the `mycelium` of the machine it runs on, which may be
  from before these words. One that ends on its own usage at `--stands`
  is said once to take no such word, and that carry and each after it
  are asked without it, so a refusal spends the order as the sentence
  before says. One that takes no `--withdrawn` takes nothing back,
  which is said.
- **It has no more carries out than the node keeps turns for.** The node
  keeps a turn of two machines for each carry until it sees that carry's
  session, an hour at the most, as many turns as it says and an older node
  one, and refuses one more between them. Refused so while carries of its
  own are out, the run waits until one came in and asks again, keeping no
  second row of that asking, and from there has no more out at once than
  were as it was refused, said once.
- **It stops short for a turn the node keeps.** Refused a turn with none
  of its own carries out, the run ends that time round: it gives and asks
  nothing more in it, says each session not asked and when to ask again,
  and asks them as it next goes round. A turn kept for the session's own
  hypha is that session's carry still under way by the node: it is left
  for the next time round and the others are asked all the same. Where
  the last time round leaves a turn refused, the run ends 75. A dry run
  reads no turn, so it may say it would ask a carry the node would refuse.
- **It lands nothing on a machine at work on over half its cores.** How
  busy the landing machine is, is its own word in the list of machines
  (`cpu.busy`, the share of its cores at work as it last said), read
  before each session; one that says no such number is landed on. Over a
  half while carries of this run are out, their arrivals may be that
  work: the run waits until one came in, saying so, and reads the machine
  again. Over a half with none out, the session is passed over as one a
  minute may free, the machine is read again before the next, and where
  the last time round leaves one so, the run ends 75.
- **It judges a machine's sessions by the word of that machine's own
  node.** A node is told another machine's sessions cut to what routing
  reads, so what says whether one may be moved (a terminal joined to
  it, when the person spoke to it, what it has standing to them) is
  whole on its own machine alone. Once both machines read fit, and
  before anything is cordoned, the run asks the machine left of its own
  sessions through the node (`mycelium sessions --on MACHINE`), and
  from then on asks it anew each time it reads the list, the answer
  laid in place of what the node was told of that machine's sessions.
  The answer says a carry without why it was refused, so a refusal is
  said with the why the node was told of that same carry, and where it
  was told of none, as `why it refused is in its own record on
  MACHINE`. Where that machine refuses the ask or is out of reach, the
  run says `nothing is judged, and MACHINE is left as it is:` and the
  node's own line, and ends 78, dry or not, with no list of sessions
  read and nothing cordoned, given or carried. One that answered as the
  run began and answers no more is asked nothing more, and the run ends
  69 as for a list that can't be read.
- **It judges by no node's list of another machine.** A node is told
  some sessions of other machines cut short: one its own sessions
  don't work with is told without `wanting` or when the person spoke,
  and one on a hypha kept from it without `wants` either. Judged from
  that, a session holding a question for the person reads as holding
  none, and would be carried onto a machine that lays no such question
  again. So where the machine left runs a node from before this ask,
  the ask ends 69 with that machine asked nothing, and the run goes
  as for one out of reach: it says `nothing is judged, and MACHINE is
  left as it is:` and the node's own line, and ends 78. That machine
  is emptied once its node runs a build that answers. The ask ends 64
  where the `mycelium` on the run's path is itself from before this
  ask and takes no such word. Of this one ask alone the run reads a 64
  so, and in the place of the usage the ask ended on it says ``nothing
  is judged, and MACHINE is left as it is: the `mycelium` on this
  run's path is from before it asks a machine of its own sessions, so
  run this with one that does``, and ends 78 the same way.
- **It takes neither machine on trust.** Both must be ready. The landing
  one must say `arrives_fenced`, and the one left that or the unit its
  sessions leave by (`leaves_by`), as the machine a person works at does,
  whose own node carries a session off it at that unit's asking. The
  landing one must carry no taint whose effect is `never`, say that a
  carry onto it lays a session's trees and lack nothing a session
  needs, read again before each session. What a carry onto it
  takes is its own line, `declared.carry_takes` in the list of machines,
  held to what a session's carry holds it to: an object of 400 characters
  or fewer whose `takes` is the number 1 and whose `roomTrees` is `true`.
  The program can't tell which session holds a tree, so a machine that
  doesn't say so is refused for every session; and the list is the word of
  the machine it runs on, so a machine that has just said it is refused
  until that machine has heard it.
- **It cordons the machine left first, where it is given the placing
  node's file of taints** (`--cordons`). A cordon is the taint an emptying
  lays, the key `cordoned` whose effect is `never`: to placement a machine
  being emptied reads as the emptiest, and one that fills as it empties
  never ends. Each node places its own starts, so it is laid twice. The
  machine's own declaration, which only root writes, by its act `cordon`,
  unless the list of machines says it holds the taint already; then the
  line `MACHINE cordoned being emptied onto MACHINE` in the file, written
  whole to a file `mktemp` makes new beside it and renamed under the lock
  every writer of the file takes (the file's name and `.lock`, opened to
  add, so one laid as a link empties nothing), waited for thirty seconds.
  Either
  failing, the run ends 69 having asked no share and no carry, and says
  which and the way on. A line another laid for the machine is left as it
  is. A dry run, a run with no file named, one asked of a worker's node
  and one whose landing machine isn't fit cordon nothing. The cordon stays
  when the run ends, whatever it moved: only `--calls-off`, with `--from`
  and `--cordons` alone, lifts it, by the machine's act `uncordon` and by
  taking this program's own line away, no other's. Called off, the machine
  keeps its sessions, so the run then takes back the order of each hypha
  with a session on it, to each machine its own lines named as emptied
  onto, read before they are taken away. It says what the node answered of
  each and ends 0 whatever that was: a list it can't read or a taking back
  refused leaves an order to lapse at its time.
- **It stops and ends no machine, and looks at no tree.** A tree
  of no living session may hold work that was never pushed, so a machine it
  emptied of sessions is not thereby safe to delete.

## What It Leaves to Others

It chooses neither machine: both are named to it. It makes no unit and no
timer, and nothing in core runs it. It reads
no session's sense, and brings nothing a carry doesn't: a folder outside a
held tree, a session's temporary folder and its running commands stay
behind. An arrival's file is written on the landing machine by the account
every session there runs as, so it is that machine's word and no proof
against a session on it: whoever stops a machine on this program's count
takes that with it.
