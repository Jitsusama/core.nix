# A Node's Look at What It Would Stop or Start, in Cases

What `../stops_starts.rs` keeps in files of their own:

- `armed.rs`: the file that arms a node, which root lays outside
  the node's state folder and which names the machines it may stop:
  how it is read, what is taken, what a line says of a machine the
  node's book of makes doesn't hold, and what the log is told as
  the arming changes.
- `listed_by.rs`: the file of root's that names the placers
  whose lists an armed node believes, a machine a line with how
  many machines its list keeps at the most: how it is read, what
  is taken, that no file names none, and that an armed node
  whose file isn't taken acts on nothing.
- `believes.rs`: what an armed node believes of what the
  machines say, and how far: a list only of a placer root's file
  names, held to the machines the node holds and to what the
  placer's line lets; how many machines a list lacks only of a
  placer; a boot only of a machine the node itself read stopped;
  and what its log is told of the placers.
- `borne.rs`: which lines of its own links file a node follows:
  a way only to a place root's arming file names a machine at,
  or to a machine that file doesn't name while it names a mark,
  read with that file each time discovery reads the links file.
- `acts.rs`: what an armed node does by its look: which line has
  it ask to stop a machine, how seldom it asks, and the asking
  itself, which stops only a make of the node's own book, or a
  machine the file says the place and asker of that says this
  node made it, on which the machine's own record and the node
  say nothing is there.
- `carried_unwhole.rs`: how many sessions this machine carried off
  that no settling says whole elsewhere, as its node says it in its
  machine's record: which session left, that a carry counted is
  written down and stays counted however old, that one whose
  session came back here is marked and counted no more until the
  session is seen on another machine, that the count holds no
  clock and is made anew as the files it reads move, and that a
  node that can't count says none.
- `cordons.rs`: how an armed node cordons a machine its watch
  would empty before it empties it: which look cordons one and
  that it moves nothing then, that one machine is cordoned to be
  emptied at a time, which later look begins the emptying, once
  the machine says no heavy run in hand and names this node as
  the one that empties it, what the node's record
  says of it, and when the cordon comes off; and that a machine
  its watch would stop where it stands is cordoned three looks
  before its stop is asked.
- `empties.rs`: how an armed node empties a machine it cordons:
  the second file of root's that says which program moves a
  machine's sessions, where they land, and how a machine emptied
  is stopped at a later look, or left up, cordoned still, to be
  emptied again. Its `empties/again.rs` holds how it asks
  another landing in the same emptying for the sessions a landing
  took no more of, and what it keeps of an emptying that left some.
- `emptied_by.rs`: how one node alone empties a machine: which
  machines a node asks to empty in its own record, which of the
  nodes that ask a machine's own node takes and how long it keeps
  it, the file of root's on a machine that names whose node it
  may take beside its maker's, that an emptying begins only once
  the machine names its node, and that a machine refuses a
  program's carry asked from any other.
- `starts.rs`: how an armed node starts a machine where its
  watch would start one: the file of the machines it stopped by
  a look, which of them a look starts and how seldom, which
  machine another stopped it starts where it has none of its
  own to ask, and the asking itself, by the book's make or the
  arming file's line.
- `dials.rs`: how an armed node has a machine it started dialled
  at once: the file of the ways to the machines beside its book
  that its provider started for it, which its discovery follows
  beside the node's links file; when a line is written, which
  look takes one out, and how many it keeps.
- `left.rs`: which machines another stopped an armed node keeps
  to start once none of its records holds them any more: what
  it holds of each machine's last record, the file of those it
  keeps, when one is kept no longer, how long it waits before
  one may be asked, and that each is asked after the machines
  it stopped itself or a record proves stopped.
- `timed.rs`: how long a start or a stop the node asked took,
  step by step, as a line of the node's timings: a stop's is its
  provider's call, and a start's goes on, by a watch of the
  machine, to its first run or session.
- `fills.rs`: how an armed node fills a machine as its link is
  let in. It holds the third file of root's, which says which
  program lays on a machine what a session there needs; which
  machines the node fills and which let-in of a machine's link
  counts; that one machine is filled at a time and none again
  inside two minutes; the program's run with the machine's name
  alone; and what a start whose link never comes keeps.
- `fills_too.rs`: the machines an armed node fills beside those
  it may stop. It holds the fourth file of root's, which names
  them, a name a line, held to the arming file's bounds; that a
  machine it names is filled and nothing else, its name never
  among those the node may stop; that only a look that is armed
  and the one to act reads it; and what a file not taken costs.
- `needs.rs`: how an armed node starts machines between its
  looks, the second need rises: how often it reads the realm's
  balance, how many readings together have it ask, that a
  placer's word counts once toward them, how many machines at
  once, how long a start it asked counts against
  the next reading, and that only a stop still under way holds
  a start of its machine back.
- `marked.rs`: how an armed node starts, at need, stopped
  machines that bear a mark root's file names and that the file
  names none of: when its provider is asked which places bear
  the mark and how seldom, which of them are asked started and
  in what order, how many may stand started by the mark, counted
  from the provider's answer alone, and that a machine so
  started is dialled and filled while the node keeps its way;
  that a look which keeps such a way on no answer asks for one,
  that an ask ends as it is let go, by a panic too, what the log
  is told of the machines the provider passed over, and what
  stops a machine the mark started.
- `listing.rs`: which machines the realm's placers list, as a
  start at need reads them where a reading asks at once for
  what the lists lack: that a started machine is out until a
  list names it, and the two bounds on such starts: the brake, a
  tenth of those listed standing started and named by no list,
  and how many root's file lets stand started for the lists.
- `whys.rs`: why an armed node stops no machine at a look: for
  each machine root's file names, the one thing that keeps the
  node from stopping it then, read from the look's own line, its
  reading and the count its watch holds, and how the look's line
  is kept with that beside it.
- `unstarted.rs`: why an armed node starts no machine that reads
  stopped at a look: the one thing that holds each one's start
  then, read from what the node holds of its askings and of
  need, its file of the machines it stopped and the records it
  keeps of the others, and said in the look's line beside why
  the machine isn't stopped.
- `left_unstarted.rs`: why an armed node starts no machine it
  keeps as one another stopped at a look: that the machine left
  the node's records, and the one thing that holds its start
  then, by the list a start asks by with those that left after
  the rest, said in the look's line as a machine that reads
  stopped says it.
- `passes.rs`: which machines an armed node's look reads the
  balance past, so that one it may never stop holds back no
  stop of another: its own, each root's file doesn't name,
  each a placer lists to place runs on and doesn't let go and
  each that booted within twenty minutes; and what its kept
  line says of those its reading passed.
- `released.rs`: how a node asks for its own machine to be
  stopped once its keeper releases it, with no look: the line of
  root's file that names where its keeper's word lies, the lines
  that name the taints which keep it up no more once released,
  what is taken as that word, the 300 s nothing must be on the
  machine together, what the log is told, and the asking, a line
  of a day's file beside the request and then the request.
- `stops_itself.rs`: how a node asks for its own machine to be
  stopped: the file of root's that arms it by naming its machine
  and may name where its keeper's word lies and the taints it
  tolerates of a machine released,
  which look has it judge, what keeps the machine up, that one
  machine goes at a time, and the asking itself, a line of the
  day's file and then one request for root to read.
- `stood_back.rs`: the looks a node stood back at that its log
  hasn't been told of, and how seldom it is told.
- `tests/`: the cases of those files.
- `tests.rs`: the cases of a node's dry look at the machines that
  cost money: when it is the one to act and how long it listens
  first, what its line says, how its log is told that it stood back
  and how seldom, what word has it look and from what folder, and
  how its lines are kept.
