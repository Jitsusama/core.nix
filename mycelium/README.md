# Mycelium

A nimble core for agent networks. One small node runs on each machine,
whether it is the one a person sits at, one on their network or one in
a cloud, and the nodes of a realm make one network of agents that talk
and share in groups. A node with no links is the whole network, so
nothing here needs a cloud.

## What It Does Today

The harness mesh's messages and presence, carried between machines:

- A message any pi session sends reaches the sessions of every linked
  machine, and theirs reach it.
- A session on another machine is seen with the machine it runs on, let
  go when it ends, and shown as unreachable while no link reaches its
  machine.
- A quest shared with `mycelium share` keeps the same record on every
  linked machine, with a journal written on both keeping both entries,
  and the same folders of its scratch, those named with `--scratch`.
- A hypha that goes by an id under `QEST` is given its id under
  `HYPH` with `mycelium rename`, on a machine no machine made, where
  no session lives on it: its record, scratch, ledger and marks there
  go by the new id at once, what its record says of the old id is
  rewritten but in the files a machine keeps under its own name, as
  a day's journal is, each machine that shares it takes the rename
  at its link's next look, and the old id finds it too.
- A quest carried with `mycelium carry --to`
  goes to another machine with
  its sessions: each carries its work into the quest's handover and ends
  here, and starts again there once its trees have arrived.
- `mycelium fork <SESSION> [-- words]` starts a new session from one of
  this machine's: it begins with the session's conversation up to its
  last finished turn, in the same folder and quest, fenced no looser,
  held in no window, with the words as its first prompt. Only the
  person, or an agent that could reopen the session, forks it, and it
  answers once the new session is present (`--join` to join it then).
- A program started with `mycelium holds add` outlives the window it
  started in, `mycelium holds` lists what is held, and `mycelium holds
  <ID> attach` takes one up again from any terminal on the machine. The
  older `hold`, `held`, `attach <ID>` and `again` still work. One that
  exits 75 is parked: its window stays, and a key or its wake file
  starts it again. One that resumes a session waits its turn, so a
  restart's sessions come back four at a time, those waiting on their
  person first; a key typed in its window starts it now. While one
  held there is at work (a turn, queued
  work, or a program that is no session), the node keeps it from
  sleeping when idle, until its battery drops below 20%. Shutting its
  lid or asking it to sleep always sleeps it.
- `mycelium attach --host` shows a conversation a pi host holds until
  the host lets it go. It exits 3 when the host let the conversation go
  back to plain pi, as a release does, so whatever runs in the window
  next can carry on as that pi, and 69 when the host stayed gone past
  its two minutes for a restart, never answered the join, or couldn't be
  reached at all, telling its holder so first; any other leaving exits
  0. A holder on the pi host's own machine keeps the window on such a
  69 as it does on 75, saying the host is away, or that none by that
  name has run here since the window opened, and starts attach
  again at a key, a focus or its wake file, and by itself after a pause
  that doubles from 15 seconds to two minutes while the host stays away.
  A window on another machine's session, through SSH, still closes.
- A session on another machine linked over SSH is joined with
  `mycelium attach --on <MACHINE>`, the words the node serves for it,
  which runs SSH there and runs it again each time the link drops,
  putting back the terminal modes the program there left set, waiting
  a second, then twice as long each time up to 30, and saying as each
  try begins, on two short rows, when the link was lost and which try
  it is (`Lost the link to <MACHINE> at <HH:MM:SS>.` and `Trying again
  (try <N>). Ctrl+C closes this window.`), so what a failed try said
  can be read through the wait after it. It ends as the join there
  ends, with its
  code; with 0 once the node says the session has ended; and with 130
  on Ctrl+C, so a window outlives a dropped link rather than closing.
  Each try after a drop runs the words the node says join the session
  now, where it says any, so a window that stands through its node's
  restart dials by the provider that node has now.
  A machine reached through a provider's program is joined the same,
  the program's own words run again each time they end as SSH does
  when its link drops, though how soon a dead way ends a try there is
  the program's own to say. A join that
  fails otherwise, on a session the
  node still lists running, keeps its window where somebody is at it:
  it says which session it was and the code its join ended with,
  joins again at Return, and closes at Ctrl+C or Ctrl+D, with 130
  whatever the join ended with, or once the node says the session
  ended. A join that ended with 3, as one does whose pi host let the
  conversation go back to plain pi, keeps no window: it says so, one
  line, and exits 3 at once, so what runs in the window next
  reads that code. A window that kept the id of a hold its session
  stands in no more, as from before that machine booted, is led on:
  it says both ids and joins the hold this machine's node says the
  session stands in now.
- Links run over SSH, so a machine needs nothing but the `mycelium`
  command and an SSH login.
- Each node serves a local socket in niri's shape, which pi, Quickshell
  or a terminal reads, and says on it what each machine is (`mycelium
  machines`, or `machines <NAME>` for one), the facts work will be
  placed by. To a terminal they are drawn as a row each, with a line
  beneath for an update that failed, a disk nearly full or a queue at
  its limit; through a pipe they stay the node's JSON lines, and `-o`
  chooses either. Beside them it says the builders this machine sends
  Nix builds to, read from Nix machines files given as `--builders` and
  `--lent-builders`: what each builds and whether it answers, a lent one
  never dialled so as not to wake what costs to run. Given its machine's
  own health daemon's socket as `--health-socket`, it carries in its
  machine the words that daemon says of the whole machine and each
  part, so every machine reads how every other stands. Given its
  realm's kit as `--kit`, a folder whose `bin` holds the tools every
  machine in the realm is to have, each session and run it starts finds
  them first on its path, its machine names them as its `kit`, and work
  needing one (`--need tool=gcloud`) goes only where the kit holds it.
  Its tools come first for agents too, so the kit belongs where none
  can write, such as the Nix store; one an account but root could
  change is put on the path of nothing it starts, and the node says
  why. A client that opens
  with `hello` is answered in the daemon
  interface every daemon on the machine
  speaks, and watches the realm's sessions, machines, messages, teams
  and networks change, each network made as `mycelium networks` makes
  it.
- `mycelium health` prints how the realm's network stands for a daily
  read, a table at a terminal and one JSON line anywhere else: each
  link and how often it dropped in the last day, for how long a link
  not up has been down, why a link was refused
  (such as a machine on another link version, saying which to update)
  while none reaches it, each machine's sessions (busy, idle, parked,
  ended or unreachable), the presences
  written in the last day still saying they run with their process
  gone, how long the node took to answer, what each link up has sent
  by the kind of frame, how much of that this machine only passed on
  for another at the least (a file a worker sent home counts as this
  machine's own), about how much of what a link sent a worker another
  worker wrote (roughly, and of workers alone: a file one ever
  changed counts, and nothing sent before this node heard of the
  other), the ten quests most of it was shared of and what of
  each was passed on, and, while this machine's node refuses its kit
  until it starts again, why.
- `mycelium balance` says how evenly the realm's machines carry its
  work: a row for each machine's load (the largest of the memory it
  uses, how busy its processors are and how long its work stalls),
  whether it is over (a machine kept lively is over once past its
  ceiling) or has room, and its busy and idle sessions; how
  far the loads spread; and a sentence for each thing wrong, saying what
  follows: a machine over while another has room, one resource spent
  while the other idles, loads spread too far, or facts too old to
  place by. Of each machine over it says too, as `would move`, the
  idle session that would leave it and the machine it would go to:
  its session idle longest, to the next in turn
  of the machines with room that refuse no work and whose facts are
  fresh, the lightest first, and one new work is kept off only where
  no other has room; where it names no machine, it says which with
  room were passed over, for facts that aren't fresh or for refusing
  work. The turns go by the names of the machines over
  that name a session, so nodes that read the same rows and sessions
  at the same time, each by its own clock, say the same in whatever
  order they hold them. A node marks the rows it answers with (a
  cordon its maker's marks give, its own taints file and its saying
  a machine it hasn't heard is out of reach are among its marks),
  and so may name
  another machine than the rest. It
  is said only: nothing carries a session by it, and a machine's
  own node still judges what may leave it (`--eases`). Its head
  also says what the machines that cost money
  carry between them: how many there are, are stopped, are out of
  reach and take work, the sessions held on those that take work, as a
  least where not all say now what they hold, and how many of their
  cores are busy, on how many of them where not all say now how busy
  theirs are. A machine's sessions are the more of what its node holds
  and what the mesh knows running there, so where it has both kinds
  the count can be short, by the fewer at
  most. Each figure is the machine's own
  word, and it is no count of what is rented: it counts the machines
  the node answers `machines` with that declare they cost money, so
  one that declares nothing, one rented
  that never linked, one past the end it
  was made to, or, while the node's book of what it made is in doubt,
  one with no end known, is its provider's to say, and with none left
  it says nothing of them, which is not none rented. In a terminal its
  table keeps the columns that fit whole and
  names those left out; into a pipe it has every one, and each of its
  sentences is one line. Its last sentence, `pack`, says whether the
  machines that cost money and take work fit on one fewer, want one
  more or stay as they are this minute, with the reason the pack
  shows and no other, the cores taken and kept free, the share of
  their memory in use and the machine that would go first; where
  the reading is followed, whether a watch holds that verdict, how
  many of its last readings it counts saying the same (the same
  verdict of the same machines, the same one to go) and, where it
  doesn't hold it, why; and, while any doesn't say its figures,
  how many do where one fewer is said of those, and the machines
  that don't with what they lack: those lacking the same
  counted together, three of them named, and each way runs in hand
  stay unsaid where a machine doesn't
  say them. It ends with the machines
  that cost money and refuse work, which aren't weighed. Where each
  of them refuses it says that alone; where none costs money it says
  nothing. A machine that takes no work stands
  `stopped` in its row where its way in says it is stopped, and
  `not ready` otherwise. Before it, a sentence `cordoned` names
  each machine new work is kept off while another machine fits as
  well, and why, in 120 characters at most with `…` after a why
  this build cut short: a machine that says of itself that it would
  rather not, by the key `cordoned`, and one its maker's marks say
  it of. The marks stand on the node that holds them alone, so a
  machine cordoned by them is named by that node and no other: a
  sentence naming none is not that none is cordoned. The why may
  be any words. A sentence `prefers not` says the same of each
  other taint a machine declares that only prefers not, eight a
  machine at most, with the key new work must tolerate to be
  weighed there as anywhere, and why: a machine that holds no
  credential for a cache it builds from may declare one, and is
  seen so where the realm is read. A
  machine that refuses work, by a taint of any key that says never,
  takes only work that tolerates that key: its row stands as
  `refuses`, a sentence `refuses` names the machines of each such
  key, three at most and the rest counted, with why where they
  share one, and no sentence offers it as a place for new work,
  though a flag in `-o json` still names it where it has room
  beside a machine that is over. Where all that refuses is what
  its own record says a session there would lack, the sentences say it
  takes runs, and of sessions only those that tolerate the key,
  apart from a machine that declares the same key and takes none:
  a run starts no session, so none is kept off, and the pack
  weighs it with the others, so it may be the one to go, though
  nothing a machine that takes sessions holds is weighed as
  landing there. A machine that declares a taint under the key
  `runs-alone` that says never is taken so too, since it says of
  itself that it takes runs and no session. One that says both
  is taken so too; one that refuses by any other key beside is
  not. A run the node itself places is kept off a machine that
  declares `runs-alone` all the same, as by any taint a machine
  declares.
  Work that tolerates `cordoned` weighs a cordoned machine as any
  other too. A machine that is over while others have room is one
  sentence `hot while cool`, however many they are: how many have
  room, how many of those are cordoned, and the one or two new work
  should go to, the least loaded of those not cordoned, or of the
  cordoned still where no machine that isn't cordoned is within
  its limits, since a cordoned machine goes before one that is
  over. Where each with room refuses it says that, and that runs
  still go to them, or to how many, where they do. A machine whose
  facts are too old to place by, dated too far ahead, or say no
  time is no place new work should go either: it is counted out
  of those new work should go to, and the flags held count it out
  of those with room too. The
  sentence `imbalanced` leans new work
  to the least loaded machine that doesn't refuse and whose facts
  are fresh, and says so
  where that one is cordoned, or where the only one left that
  doesn't refuse has facts that aren't fresh. In `pack`,
  `cordoned`, `refuses` and
  `would move` alone, a name that couldn't be a machine's, or
  that holds no letter or digit, is said in quotes as it was given,
  in plain ASCII with any other character as its escape, and cut
  short past 64 characters drawn.
  `-o json` prints the same as one JSON line, what the machines that
  cost money carry as its `paid`, why new work is kept off a machine
  as that machine's `cordoned`, left out where it isn't, each
  other taint it declares that only prefers not as a `key` and a
  `why` in its `prefers_not`, left out where it declares none, why a
  machine refuses as its `refuses` and by which key as its
  `refuses_by`, both left out where it doesn't, that runs go there
  still as its `takes_runs`, said only where all that refuses is
  what its own record says a session there would lack, what a machine's
  way in said where that says it is stopped as its `stopped`, left
  out where it isn't, what a machine over would move as its
  `would_move`, the `session` by its address and the machine `to`,
  each left out where there is none, and whether they
  could carry it on one fewer as its `pack`. That weighs those
  that cost money and take
  work, how many as `machines` and how many of them with room as
  `roomy`, but for one that runs within another, whose cores and
  memory are its host's, and but for each that refuses work by a
  taint that says never, named in `refusing`, in order, since
  placement sends it no work that doesn't tolerate its key and its
  free cores carry nothing of another's; one that takes runs still
  is weighed and is not named there. Those of `refusing` being
  emptied, which refuse by the cordon's key, that hold a run in hand
  or a session are named in `laden`, in order, left out when none
  does. Their work lands on the rest, so the cores taken on them are
  said as `laden_cores` and the pack reads `one_fewer` only where the
  rest would carry those too, their memory and sessions with them.
  Where one of them doesn't say its figures `laden_cores` is left
  out and the pack never reads `one_fewer`. One that refuses by
  another key keeps the work it holds and changes nothing. It says
  of those weighed the `cores` work
  may use on them and the
  `cores_taken`, counted as a run that names its cores is placed (on
  one that says its cores busy, by those and not by what its runs
  asked) and
  held on each between none and all of its cores; their `memory` and
  the `memory_used`, in bytes; the `overhead_cores` kept free between
  them, which is the cores of the two largest of them (`overhead_by`
  `two_largest`; a node from before this says `largest`, the cores of
  one) until a realm declares the number; and the `emptiest`,
  the one holding the fewest sessions, then with the fewest cores
  taken, then first by name, where there are two or more, passing
  over each that declares itself `kept`, which is never the one to
  go. Those are named in `kept`, in order, whatever else is said
  and whether weighed or refusing,
  and where every one is kept the `emptiest` is null and the verdict
  `as_is`, unless they want one more. The emptiest's `in_hand` is
  how many heavy runs its node says it has in hand, running and
  waiting summed; only a line kept by a build from before it says
  none of it. A machine's word reaches the
  reading only through builds that say it, so `kept` is where to
  check that it arrived, and a machine that runs within another
  keeps nothing by it: its host says it. Work
  may fill half of the cores left once the overhead is set aside:
  the share a machine may spend of its own processors and still
  take more, `ROOM_PROCESSOR`, 0.5 (0.75 in a node from before this).
  Its `verdict` is `one_more` where more cores than that are taken,
  or where no machine that takes sessions has space for more (none
  at all, where none takes sessions), so fewer than three machines
  want another as soon as a core is taken; `one_fewer` where, with
  the emptiest gone, two or more are left, the cores taken fit in
  half of what the rest have past their own two largest, the memory
  in use fits in four fifths of theirs, and one of the rest has
  space, what a machine that takes sessions holds being weighed
  against the space and memory of the others that take them alone;
  and `as_is` otherwise. Beside `one_fewer`, and beside no other
  verdict, `emptiest_first` lists by name each machine that may be
  drained and whose going alone the rest would carry so, the
  `emptiest` always its first and the others as the emptiest is
  chosen; and `fewer` says how many from the front of that list
  could go together, each weighed with all before it gone, the
  count ending at the first the rest wouldn't carry. So a reader
  that may not take the first takes the next, the verdict still
  deciding, and a pick that passes one over is a set this reading
  didn't weigh, which the next reading weighs as it stands. Each
  is left out of a line where it says nothing.
  `unplaced` is what machines SAY they hold for placing on others,
  summed as `runs`, `cores` and `longest_seconds` over each machine
  counted that says it, weighed or not: a machine silent, or on a
  build that says no such thing, counts as none, so the figure is a
  floor, and a line leaves it out where none says it. `said_by`
  names the machines whose words made the sum, in the order read,
  so a look tells whose word moved a verdict. Its cores
  count whole beside the cores taken wherever `one_fewer` is
  weighed, and toward `one_more` only once the longest has waited
  900 seconds: a burst the next pass places asks for no machine.
  Nor do they where the lists said are short of no machine, however
  long a run has waited: it waits on what a machine more won't give.
  `listed` is how many machines the placers' lists name, over the
  lists of machines a link reaches, there only where a machine
  says a list. Where it is there, `stale` isn't and `machines_short` is
  two or more, the verdict is `one_more` at once, however short a
  time a run has waited and whatever the cores come to: the placers
  have counted that their next pass places none of those runs.
  `cores_taken` stays what the machines weighed carry. No
  `one_fewer` is said while the longest has waited 900 seconds or
  more, or while a machine said it more than 600 seconds from now,
  which `stale` says, there only when true; a watch spares
  `one_fewer` through the ten readings after either, and for ten
  minutes after the last reading in which a machine said it.
  `more`, beside `one_more` and no other verdict, says how many
  machines' worth the cores are short: the shortfall over half the
  largest weighed machine's cores, rounded up, one at the least,
  and never more than `unplaced.machines_short`, the sum of what
  machines say their placers' lists are short of, where any says
  it: so it may be none. Where `one_more` is said at once by what
  the lists lack, `more` is `unplaced.machines_short` itself. Where
  none says it the cores held
  unplaced still ask for `one_more` and raise `more` by none: it
  counts what the weighed machines' own cores are short, since a
  word that names no list is a file any command of its machine's
  account may write. A node that acts on it starts one at a look
  and reads again, and between two looks as many as `more` says.
  `waited` is the runs nodes SAY they turned away for want of cores
  or memory, summed as `runs`, `cores` and `for_memory` over each
  machine a reading counts that says it, weighed or not, with
  `since`, the second the one that has waited longest was first
  turned away: a machine silent, stopped, or whose facts are too
  old to place by, counts as none, so the figure is a floor, and a
  line leaves it out where none waits. While any is said one fewer
  is not: a node sent the run nowhere at its last asking. Its cores
  join no sum a verdict weighs. Where `since` is 900 seconds old
  and no machine has room, one more says `more` 1 at the least,
  though the placers' lists are short of none; where a machine has
  room none is asked for, since a node reads a machine with a run
  waiting at its door as taken whatever its load, and the sentence
  says the run is a placer's to mend.
  While any of them doesn't say its figures now
  it is listed in `unsaid` as `{"machine": "tern", "lacks":
  ["runs_in_hand"]}` and counted as no room and no load: the sums
  and the emptiest are of those that say, a silent one is never the
  one to go, and the rest set aside the cores of the two largest
  among themselves and the silent. Of such a part only `one_fewer`
  is said, where it holds of them; otherwise the
  sums, the emptiest and the verdict are null rather than guessed,
  since a silent one may hold the cores the rest are short of, as
  they and `overhead_cores` are null where one shows no cores. Then
  `short` is true where those that say lack the overhead among
  themselves, and is said in no other line. Nor is anything said of
  a part beside a machine that lacks `fresh_facts` or `room`: it
  may be down, with its work about to land on the rest. `roomy` and
  `machines` stay of every machine weighed, a silent one among them.
  What it `lacks` is each of these that holds, in this order:
  `fresh_facts`, where its facts are dated more than 150 seconds from
  now, before or after, or at no time it says; `busy_share`, where it
  says no share of its cores busy and declares no cores; `cores`,
  where it says none; `runs_in_hand`, where it says its cores and what
  its runs in hand take of them isn't known; `memory`, where it says
  none; and `room`, where it says none. Facts and a room are late by
  minutes and said again by a machine that is up. A share, cores and
  memory stay lacking until its node says them. Runs in hand stay
  lacking for good where no queue's record is read there or its node
  is too old to pass them on, or its harness too old to say them,
  and otherwise until its room is heard again, the record its node
  reads is kept again, or no run in hand is left whose cores nothing
  says or covers. Its `weighed`
  names the machines weighed, in order, those in `unsaid` among
  them. A machine out of reach is counted by the last it said
  while that is no older than may be placed by, two and a half
  minutes, and its node hasn't said it left: it is weighed, named
  as refusing or summed in `unplaced` as if it were ready, its row
  saying `ready` false the while, so a node that starts again on a
  new build moves no verdict. One stopped is never counted.
  A reading acts on
  nothing, and a verdict is one minute's word, which one run starting
  or ending turns. So in each line `--follow` writes, the pack's
  `held` says what the follower's watch holds of it, as `{"verdict":
  "one_fewer", "machine": "skiff", "readings": 9}`. Its `readings` is
  in how many of the last ten readings, the line's own among them and
  none from ten minutes before it or more, the line's verdict was
  said of the same machines weighed, the same of them saying their
  figures and, where it is `one_fewer`, of the same
  emptiest; but where the line says `one_fewer` of an emptiest
  that holds no session, in how many `one_fewer` was said of that
  machine, whatever was weighed beside it, since nothing lands
  anywhere when it goes and a realm whose machines change every
  few minutes would else stop none; its `verdict` is that verdict
  where that is eight or more,
  and null otherwise; its `machine` is the emptiest, said only where
  `one_fewer` is held. `one_fewer` isn't held while any of those
  readings said `one_more`, was `short` or kept the machine it
  names; `one_more`
  is held whatever they said. Nor is `one_fewer` held until the watch
  has taken ten readings since its count began, so a follower started
  again names no machine on fewer than it looks back over, nor does
  one left fewer than eight readings to look back over, as by four
  missed of the last ten, together or apart, whose count begins
  again there, so one that keeps missing a reading in four names
  none; a line
  that holds one off for that alone says, as its `taken`, how many
  the watch has taken, and no other line says it. A
  minute that says no verdict counts for none, and so does a minute
  nobody read, since only readings of the last ten minutes count: so
  nothing is held on a guess, nor with more than two of those minutes
  unread or saying otherwise, and a verdict said of other machines,
  as before one was made or let go, silent or not, or a silent one
  spoke, earns its
  eight again. The
  minutes are the follower's clock's, as each line's `at` says them:
  a reading dated before the one it follows, as by a clock set back,
  begins the count again, and so does one that says no time.
  A `pack` with no `held` was written with no watch that holds one: a
  reading that isn't followed, or a follower of an older build; and a
  `held` with a part this build doesn't know reads as none.
  Whatever drains a machine or has one made begins only on a
  `verdict` held in a line whose `at` is within two minutes of now,
  since the latest line outlives a follower that stopped, and from
  one follower's lines, since two on one folder each hold their own.
  `held` says when to begin and never whether to go on: it is gone the
  minute its verdict isn't said. It knows nothing of what is under
  way either: a machine being made isn't weighed until it is ready,
  so `one_more` stays held while it starts, and each figure is the
  machines' own word.
  Beside `held`, the pack's `would` says what the follower's watch
  would do by it, as `{"act": "stop", "machine": "skiff", "since":
  "2026-12-15T12:00:00Z"}`, and nothing is done by it: it is a dry
  run of the stopping and starting of machines by demand, so a day of
  kept lines says what that would have done. Its `act` is `start`
  as soon as `one_more` is held, and names no machine. It is `stop`
  or `empty` only once `one_fewer` has been held of the same machine
  in every line since one read twenty minutes before or earlier:
  `stop` where the pack's emptiest, that machine, holds no session
  and has under one core taken in each of those lines, but for
  one carried past as below, and `empty`
  where it holds some in each, which would move first, whatever
  heavy runs it says `in_hand`: runs are lent to whichever machine
  has cores free, so few machines say none for twenty minutes
  together, and a node that empties one turns new work from it
  first and moves no session until it says none. Its
  `since` is the `at` of the first of those lines. A line that holds
  nothing, holds `as_is`, names another machine, says no time, is
  dated before the one it follows or more than two and a half
  minutes after it begins the twenty minutes again, and so does one
  in which the machine holds sessions where it held none, or none
  where it held some, or holds none and says a run in hand, or
  holds none and has a core or more taken in two lines running or
  in a line that says no count of its runs, as by a run lent to
  it: a machine just
  emptied, or one with no session just done with its work, is quiet
  for twenty minutes before it would stop or be emptied. One line
  alone in which it holds none, says no run `in_hand` and has a
  core or more taken is carried past and says no `would`: a core
  is taken where one was busy over the five seconds the machine
  last measured, which a machine that only keeps itself is now
  and then, so a run begun outside its queue is seen a minute
  later than it was. One line
  that holds nothing doesn't begin them again: a line whose `held`
  says no verdict, fewer than eight `readings` and no `taken`, while
  its own `verdict` is `one_fewer` and its emptiest that machine,
  holding sessions as before, or none with no work in hand, the pack
  neither `short` nor keeping it. Its watch is short of readings of
  the machines weighed and nothing else, as when one of them read
  stale for a look, so the count is carried past it, seven such
  lines together at the most, and it says no `would`. Until
  they pass, as in a line with no `held`, there is no `would`, so a
  line without one says the watch holds nothing, hasn't held it long
  enough or wasn't looking, and doesn't say which. Its `machine` is
  the pack's emptiest, said again in each line while it holds.
  Beside `stop` or `empty`, and never beside `start`, its `abreast`
  lists by name the machines that may go at once with `machine`,
  the emptiest first as this line's `emptiest_first` has them: each
  stood among the first `fewer` of `emptiest_first` in every line
  the verdict was held over, `machine` itself is never among them,
  and the key is left out where none may. Nothing is said of what
  each of them holds, so whatever acts on it empties one that
  holds sessions before it stops it and leaves one with work in
  hand until that is done. A build from before `abreast` reads a
  line that says it as saying no `would`. What it says a machine
  holds is what the follower's node knows, never the machine's own
  word. One with a part this build doesn't know reads as none.
  A node looks the same way itself, dry, while the folder
  `stops-and-starts` of its state folder holds a file `word` that
  reads `dry` and nothing more. It looks each minute, says in its
  machine's record when it looked (`stops_and_starts`), judges
  whether it is the node to act among those that say the same, and
  keeps a line in that folder, a file a day, as `{"at":
  "2026-12-15T15:00:00Z", "machine": "skiff", "word": "dry",
  "acts": true}`, with the `would` of its own watch where it holds
  one and, under `unknown`, the machines that kept it from being
  the one, eight at the most and the rest counted under
  `unknown_more`. A line whose `acts` is false says why beside it:
  `"listening": true` for the three minutes after a node's first
  look, when it has met no machine a link hasn't spoken of yet and
  is the one to act on nothing, or `yields_to` with the machine it
  stood down to, the first by name among those that look. Its
  line says `"empties": true` where it is the node to empty
  machines, which is judged apart (below), or `yields_emptying_to`
  with the node that empties, where it stood down to one. It judges
  one record of each name, and of another machine only one a link
  spoke of since the node began; of its own it judges nothing. By
  that word it asks no machine and no
  provider anything. No folder, no file and
  any other word are off, and so is a file or a folder another user
  owns or that its group or anyone may write, and a link where
  either goes; the word taken away ends its looks
  at the next with no restart, and a word that can't be read at a
  look costs that look and nothing the node held. Its log says, once
  at each change, that it looks, that it looks no more, why a
  word isn't taken or wasn't read, and that a word not read is read
  again; and the looks it stood back at
  with the machines unknown at them, once in ten minutes at the
  most. Nothing in mycelium lays the word and nothing passes it
  between machines: whoever can write the node's state folder can,
  a session of the node's own user among them, which is why this
  word acts on nothing and the word that arms a node lies
  elsewhere. A node that looks dry says the `stops_and_starts` one
  that acted would, and each waits on the other alike: a build that
  acts is to say more than `looked` and to read one that says
  `looked` alone as a node that acts on nothing.
  A node that looks acts only where root armed it, by a file at
  `/etc/mycelium/stops-and-starts` that root owns and nobody else
  may write, under one name, in a folder held to the same, each
  opened past no link: where no session runs as root, none lays it.
  It reads `armed` on its first line and then the machines the node
  may stop, a line each: a name alone for a make of the node's own
  book, or `MACHINE PLACE ASKER` for a machine the book doesn't
  hold, as one made beside the node and reached by a line of its
  ways, saying what a line of the book would: the place its
  provider knows it by and whom it was made for, never the person.
  One line names no machine: `lists MOST`, the word and one word of
  digits, 512 at the most, which arms the node to start machines
  for what the placers' lists lack, MOST of them standing started
  so at a time. With no such line it starts none for a list's
  count and reads no list, and its log says so once; `lists` alone,
  or with a place and an asker, is a machine's line. A node from
  before that line takes a file holding it as not taken.
  Another line names no machine either: `mark WORD MOST ASKER`, a
  mark of 1 to 32 of `a` to `z`, `0` to `9` and `-`, a count of
  digits, 512 at the most, and whom the provider is told asks,
  never the person. It arms the node to start, at need, stopped
  machines that bear the mark, none of which the file names. Where
  two readings together say one more and the machines the file
  names give fewer than are wanted, the node asks its one provider
  which places bear the mark, as `PROGRAM list --mark WORD`, and
  asks the stopped ones started for ASKER, the last stopped first,
  until MOST stand started. It counts from that one answer every
  place bearing the mark that isn't stopped, whoever started it,
  and keeps no count of its own, so a node begun again counts what
  stands. The mark only starts: no machine is stopped, cordoned or
  emptied for bearing it, and a mark taken off a machine stops
  nothing. A machine so started is stopped by what stops any
  machine the file doesn't name: its own node, where root armed
  that node to ask for its own stop, or a hand. Until one of the
  two stops it, the mark adds the cost of as many as MOST
  machines. What vouches for a machine is its provider and never
  the mark, which says who labelled a machine and not who made
  it: the program says only places it would start for ASKER, and
  passes over a machine that bears the mark and that it wouldn't
  start, naming it beside its answer.
  The node's log says which were passed over, once for as long as
  the program's words stand; such a machine is counted and started
  by nothing, and stops no start of the others. The node
  passes over its own machine, one the file names and one cordoned
  outright, and starts none while its taints file is unread. The
  provider is asked before every such start, and after an answer
  that began none no sooner than a minute on. A machine so started
  is dialled as its start ends and filled as its link is let in,
  for as long as the node keeps the way to it. A node that begins
  again holds no answer, so the look that finds it keeping such a
  way asks the provider which places bear the mark, with no need
  said, and lets go the way to a machine the answer leaves out
  that doesn't say itself; once an answer is taken no look asks.
  `mark` alone, or
  with a place and an asker, is a machine's line; one of its four
  words that could be no mark, count or asker is a file not taken,
  and so is a file holding the line to a node from before it.
  A second file beside it, `/etc/mycelium/listed-by`, held the
  same way, names the placers whose lists the node believes.
  Its first line reads `listed-by`, and each line after it is a
  placer's machine, `MACHINE MOST`: the machine that says the
  list and how many machines that list keeps from a stop and
  counts as listed at the most, 1 to 256, for 8 machines at the
  most. The node's own machine is named as any other. A list is
  the word of its
  machine's worker account, so the node believes one only of a
  machine this file names, and of it only the machines the
  arming file or the node's book holds, in the order said, MOST
  of them at the most. How many machines a list lacks
  (`machines_short`) is believed only of such a machine too:
  another's count is believed where it is 0 and else is no
  count. No file names no placer, so no list is believed, none
  keeps a machine up and none is started for one, and the log
  says once which placers it believes or that the file names
  none. A node from before this never reads the file, so it is
  laid before such a node is replaced. Where the arming file is
  taken and this one isn't, the node acts on nothing by its
  looks, and its log says which file isn't taken and why.
  The word alone arms it for no machine, no
  file is off, and anything else is a file not taken, which is off.
  It is read at each look and kept by none, so the file taken away,
  a name taken out of it or the word `dry` taken away ends the
  node's acts at the next look with no restart; the log says once,
  as it changes, for which machines the node is armed, why a file
  isn't taken, and that none arms it any more. An armed node's
  lines say `"word": "armed"` and, under `machines`, why the look
  stopped none of the machines the file names: an entry each, in
  the order of their names, as `{"machine": "osprey", "sessions":
  0, "in_hand": 0, "why": "quiet", "quiet": 120}`. Its `sessions`
  are those the node knows the machine holds, and `in_hand` the
  heavy runs it says it has, said only of the machine that would
  go first where it says a count. Its `why` is the one thing that
  keeps the node from stopping it at that look, the first of these
  that is so: `listening`, `stands-down` and `unknown`, each as
  the line's own keys say it of the node, the last two with the
  other machine under `of`; `own` for the node's own machine;
  `stopped` for one its way in says is stopped; `kept` for one
  kept by its own word; `refuses` for one that refuses work;
  `left` for one the reading weighs no row of and the node keeps
  to start as having left its records, which is no proof that it
  stopped; `unweighed` for any other the reading weighs no row of;
  `listed` for one a placer lists and `booted` for one that
  booted lately, each read past by the look as below;
  `another` where the watch counts one fewer of another machine,
  named under `of`; `at-work` for the machine that would go first
  with work in
  hand, with the seconds counted under `quiet` where the watch
  carried its count past this look; `no-fewer` where the watch
  counts one fewer of none;
  `quiet` where it counts one fewer of this machine and hasn't for
  twenty minutes, with the seconds it has under `quiet`; and `due`
  where its watch would stop or empty the machine at this look,
  which the lines of the asking or the emptying carry on from. An
  entry whose `why` is `stopped` or `left` says too, under `start`,
  where
  the machine's start stands at that look, the first of these
  that is so: `asking` where an asking of it by the node is
  under way, a look's or a start at need; `started` where a start of
  it at need ended well inside ten minutes and no reading counts
  it, or, where `one_more` is said at once by what the placers'
  lists lack, no list names it; `just-asked` where an asking
  of it ended inside twenty
  minutes, however it ended; `stop-unproved` where the node didn't
  stop it by a look and its provider's word of the stop is under
  twenty minutes old or says it runs still, and of one that left
  where the node found it gone under twenty minutes ago, the
  node's taints file sets it aside, or a record says that file
  was never read; `no-need` where the
  look's watch would start none and no two readings together
  between two looks say one more, as a start at need asks of
  them; `settling` where one more is
  wanted and the starts that are out cover it, or a look's start
  ended well inside ten minutes, which is one start out and no
  more where `one_more` is said at once by what the lists lack;
  `unlisted` where more is wanted at once by what the lists lack
  and the machines the node started for them in the last hour that
  no list names, stopped again or not, come to a tenth of
  `unplaced.listed` rounded up, one at the least, or more;
  `lists-most` where more is wanted at once by what the lists lack
  and as many machines stand started for them, listed or not, as
  the line `lists` of root's file lets, each counted from its
  asking until its record reads stopped again;
  `another` where more is wanted and
  another machine is asked first, named under `of`; and `due` where
  it is the one a start would ask next. `due` says a start would be
  asked, by the readings between two looks or by a look whose watch
  holds one more, and not that one was: the start's own line says
  how it went. An entry says no `start` where the node's file of the
  machines it stopped can't be read. A file that names no machine
  adds no `machines`. Where such a node is the one to act
  and its watch would stop a machine the file names, it cordons
  that machine first, as one it would empty is cordoned below,
  says in a line of the day's file that the cordon began, and
  asks nothing at that look. Its stop is asked no sooner than
  the third look on, three minutes or seconds under, at a look
  where its watch would stop it still: a placer that reads the cordon
  sends new work there last meanwhile, and the record the stop is judged
  by is measured once the cordon stands. It asks one machine stopped
  at a time and none again
  inside twenty minutes of its last asking's end. The asking
  judges anew:
  the machine is a make the node's own book holds standing, its
  time not up, whose provider the node still asks, or else one
  the file says the place and asker of, which itself says this
  node made it, stopped by the one provider the node asks; and the
  machine's own record, said within a minute and a half, and what
  the node holds of it say nothing is there, weighed as a link that
  would rest is. Then its provider is asked `PROGRAM stop PLACE`,
  told whom the machine was made for, and given five minutes. How
  an asking ended is a line of the same day's file, as `{"at":
  "2026-12-16T09:00:00Z", "machine": "skiff", "word": "armed",
  "stop": "osprey", "ended": "stopped"}`: `ended` is `stopped`, or
  `{"kept": [..]}` naming what keeps the machine up (`sessions`,
  `parked`, `unheard`, `holds`, `runs`, `untold`, `leaving`,
  `tells`, `starting`, `handed`, `carries`, `lasting` for a machine
  that is no worker of the node's, `old` for a record said too
  long ago, `kept` for a machine kept by its own word, and
  `emptied_by` for one whose own record names another node as
  the one that empties it), or
  `{"not_ours": WHY}`, or `{"refused": WORDS}` with its
  provider's words. Any doubt leaves the machine up.
  An armed node reads the balance past each machine it may
  never stop: its own and each the arming file doesn't name.
  It reads past each machine a placer lists to place runs on
  too, as the placer's machine says its list (`runs_listed`),
  so one that stands idle between two runs while a placer's
  count stands on it is never the one to go. The one a list
  lets go (`lets_go`) isn't read past. A list is taken only
  from a machine root's file names a placer's
  (`/etc/mycelium/listed-by`), as far as that file lets, and
  only while a link reaches that machine at that look, so it
  keeps no machine up once its placer's machine is out of
  reach; and where two machines say a list each, what either
  names is kept and none is let go.
  And it reads past a machine that says it booted within
  twenty minutes, so one started at need has that long for
  what it was started for to reach it, or for a placer to list
  it, before its idle count begins. A boot is believed only of
  a machine the node itself read stopped, on its provider's
  word, within twenty-two minutes, in memory alone: one that
  says a boot and never read stopped to this node is weighed
  as any machine.
  Each is weighed as any machine and is never the one to go,
  so the verdict is of the first machine the node may stop,
  and the look's line says which of them stood before the
  machine its reading names, as `"passed": [{"machine":
  "tern", "why": "unarmed"}]`, `why` being `own`, `unarmed`,
  `listed` or `booted`, eight at the most and the rest counted as
  `passed_more`. A look whose reading names no machine, or a
  machine that none it read past stood before, says neither,
  and a node that isn't armed reads past none.
  Where every machine that could go is one the node
  reads past, its reading names none and says they stay as
  they are, as where every one is kept. A machine the node
  asked to stop, and whose stop was refused, is not read past:
  while it is the emptiest it holds back those behind it.
  A machine its watch would empty is emptied where root says how,
  by a second file at `/etc/mycelium/empties`, held as the arming
  file is, that reads `empties` and then, on its second line, the
  whole path of the program that empties a machine. No file
  empties nothing, and so does one not taken and a node that
  shares no quests, each of which the log says once. A third
  file at `/etc/mycelium/fills`, held and read the same way,
  reads `fills` and then the whole path of the program that
  fills a machine as its link is let in; no file fills nothing.
  A fourth file at `/etc/mycelium/fills-too`, held the same way,
  reads `fills-too` and then a machine's name a line: the node
  fills each as it fills those it may stop, and does nothing
  else to it. It is never stopped, cordoned, emptied or started
  by that file's word. No file names none, and so does one not
  taken, which the log says once.
  Where
  the node is the one to empty
  and its watch would empty a machine the arming file names, any
  but the machine that keeps copies, it cordons that machine and
  moves nothing yet, whether or not the machine is its to stop:
  it gives it the mark `cordoned`, which only prefers not, so its
  own placing sends new work there last, and it says the machine
  under `cordons` in its own machine's record, so every node that
  hears that record does the same for a machine that names this
  node as its maker or as its emptier. One machine is cordoned
  to be emptied at a
  time: while one is, the node cordons no other so, whichever its
  watch names. A line
  of the day's file says the cordon began, as `{"at":
  "2026-12-16T09:00:00Z", "machine": "skiff", "word": "armed",
  "cordon": "osprey", "began": true}`, and one says it ended and
  why, with `"ended": WORDS` in place of `began`. At a later look
  where the machine's own record, said within a minute and a
  half, says no heavy run in hand, running or waiting, and names
  this node under `emptied_by`, the node
  runs the program over every session there, as
  `PROGRAM --from MACHINE --to LANDING --all --realm REALM --why
  WORDS --arrivals FOLDER --state FOLDER`, its arrivals read
  back from the folder the node keeps each quest's scratch in
  and its state kept in `empties/` of the folder its looks are
  kept in: one emptying at
  a time, beside its askings, none of a machine again inside
  twenty minutes, and the program given two hours. A machine that
  says a run, says no count of its runs, names another node or
  none, or isn't heard waits,
  cordoned, whatever the watch names meanwhile. The sessions
  land on a machine of the look's reading that is weighed in the
  pack, takes work, has space, is over no limit and spends half
  its processors or less, the least loaded first and one the
  watch would itself let go last; with none, nothing is moved. A
  program that ends well leaves the machine cordoned and waiting:
  from two minutes on, so the machine has said itself since, the
  node asks it stopped at a look before any other, by the same
  judging, so it is stopped only once nothing is there. A
  session the program passed over, as one in a turn, keeps the
  machine up and cordoned, as does a program that ends any other
  way, and it is emptied again no sooner than twenty minutes on;
  one not stopped in an hour and a half is asked stopped no
  more until it is emptied again. A machine sends one machine
  only as many hyphae on its own word as a machine takes on one
  machine's, and its node refuses the carry of one more, so the
  program says which sessions stayed for that: as a run closes it
  writes `another-landing.tsv` in its state folder, a row a
  session, which the node takes away before each run and reads
  once a run ended 0. Rows have the node run the program again in
  the same emptying, as `PROGRAM --from MACHINE --to NEXT --only
  ADDRESS` for each address a row names and its other words as
  the first run had them, NEXT being the first landing its latest
  look named
  that is neither the machine emptied nor one this emptying
  asked: eight landings an emptying at the most, each once and
  each run given the two hours whole, and none further once the
  node isn't armed, its latest look would empty nothing with
  this program, the machine isn't its to empty or isn't
  cordoned. An emptying that ends with such sessions on the machine
  is not kept as emptied: the machine is asked stopped by none of
  it, stays cordoned, and is emptied again no sooner than twenty
  minutes on. A file that doesn't read ends the emptying as a
  program that ended badly does, and a program from before the
  file leaves none, which reads as a machine emptied. The cordon
  comes off, and the
  machine takes work as any again, where the watch holds one more
  or holds that the machines stay as they are, where the arming
  file names the machine no more or the node is armed no more,
  where the node's reading says the machine is kept, whichever
  machine the watch names then, and once the machine is
  stopped; it stays while the watch holds
  nothing, as one short of readings does, and while it holds one
  fewer of another machine. No machine is stopped,
  emptied or not, while the program's file of what stayed
  (`stayed-needed.tsv` in its state folder) holds a path of that
  machine that may be needed and no later row ends, nor while
  that file doesn't read: such a machine is kept by `stayed`. An
  emptying is a line of the day's file as its program is begun,
  with `"began": true` where its end has `ended`, since the
  program may run for hours; and its end is a line too, as `{"at":
  "2026-12-16T09:00:00Z", "machine": "skiff", "word": "armed",
  "empty": "osprey", "to": "tern", "ended": "emptied"}`: `ended`
  is `emptied`, `no_landing`, `{"not_ours": WHY}`, or
  `{"unemptied": {"code": N, "said": WORDS}}` with the code the
  program ended at and its last words, or `{"left": {"sessions":
  N, "said": WORDS, "next": LANDING}}` for a run that left N
  sessions whose carry the machine's node refused for how many
  hyphae it sent that landing on its own word, with the refusal's
  words and the landing asked next, or with `"why": WORDS` in the
  place of `next` where none is asked and the emptying ends
  there. That `why` is one of six sentences and no free text:
  `this node is armed no more`, `its latest look would empty
  nothing with this program`, `MACHINE is cordoned no longer`,
  `it asked 8 landings, its most in one emptying`, `its latest
  look names no landing it hasn't asked`, or why the machine
  isn't this node's to empty. Each run is a line as it begins and
  a line as it ends, so the day's file names every landing asked.
  Which node empties is judged apart from which stops and starts.
  A node that the file at `/etc/mycelium/empties` tells to empty
  machines says `empties` in its machine's record, armed or not,
  and of the nodes that say it the one to empty is one on a
  machine some machine made before one on a machine no machine
  made, by name within each: so emptyings run from a machine paid
  for by the hour while one is heard, and stops and starts stay
  with the first by name. Two such nodes that don't hear each
  other both judge themselves the one, so the machine settles it.
  A node names under `empties` each machine it cordons to be
  emptied; the machine's own node takes one node that names it
  and says which under `emptied_by` in its own record; and a node
  begins its program only at a look where that record names it.
  A machine takes its maker's node, or the node of a machine the
  same maker made that a file of root's on the machine itself
  names: `/etc/mycelium/emptied-by`, the line `emptied-by` and
  then a machine's name a line, eight at the most, owned by root
  as its folder is and written by no other. Where there is no
  file none is named,
  and one that reads otherwise is taken for none of its names;
  the node's log says which it read as that changes.
  The machine keeps the node it took while that node names it and
  is heard, and takes another once it names it no more or its word
  has stood three minutes. A node keeps naming a machine while
  its program runs there, though it stands down meanwhile, so an
  emptying is left whole, and while its file of what stayed holds
  a path of that machine that may be needed. No node stops a
  machine that names another node, whose keep word is then
  `emptied_by`, and the machine's node refuses a program's carry
  asked from any machine but the one it names. A program on the
  machine it names has its carry taken as one on its maker has,
  though only to a machine that maker said was given the hypha:
  the node there asks it of a machine that names it, and the
  machine's own end of their link hands it on only where
  something held the asking machine to its name before it said
  one. A node that
  empties a machine it holds no way to stop leaves the stop to
  the node that does: its own asking ends `not_ours`, and the
  machine waits cordoned for the other node's look.
  Where its watch would start one more machine, the node starts
  one the arming file names that is stopped, first one it
  stopped itself by a look: each machine an asking of its
  stopped is kept, a name a line, in the file `stopped` of the
  folder its looks are kept in, and the last stopped that the
  arming file names still and that doesn't say itself now is
  asked started, by the make its book holds standing, for whom
  it was made, or, for one made beside the book, at the place
  and for the asker the arming file says. Where none of those
  may be asked it starts one another stopped: a machine the
  arming file names whose record reads stopped on its
  provider's word, as the node's own way in to it said since
  the node began, for twenty minutes or more, the last stopped
  first; one made beside the book only where the record the
  node keeps of it says this node made it, as for a stop. Past
  those it starts one another stopped that none of its records
  holds any more, as none holds for long a machine its provider
  stopped: a machine the arming file names that leaves the
  node's records, its last record having said this node made it
  and not that it is cordoned outright, is kept, a name a line,
  in the file `left` of that folder, until it is among the
  records again or the arming file names it no more. One so
  kept may be asked once the node, as it runs now, first found
  it gone twenty minutes ago or more, the last gone first, and
  none that the node's taints file sets aside is asked. That a
  machine is gone from the records doesn't prove it stopped:
  one that runs and that no way names for twenty minutes is
  asked started too. One that left while the node didn't run,
  or before the node held a record of it, is kept by nothing
  and stays the person's to start. One
  that reads stopped and runs still, its link at rest or
  holding the node off, is none to start. Nor is one, whoever
  stopped it, that is cordoned outright, the mark `cordoned`
  on it as a taint that says never: it would come up and take
  no work. It reads so by the last record the machine said,
  which stands while it is stopped: that mark lifts only once
  a person starts the machine and the machine says itself
  without the mark. It reads so by its maker's marks, for as
  long as the make stands. And it reads so by a `never` line
  of the node's taints file (`--vias-taints`), which a person
  takes out again while the machine is stopped, and which bars
  only a machine whose record is there and declares something.
  The node's own cordon only prefers not and bars no start, nor
  does a `prefer_not` line of that file, nor a taint of any
  other key, whatever it says. While the
  taints file has not been read the node starts none, as it
  makes none: it can't tell which machines the file sets
  aside. A start is one of its
  askings: one at a time, and none of a machine inside twenty
  minutes of its last, so a machine just stopped isn't started
  nor one just started stopped; and after a start that ended
  well none begins for ten minutes, in which the machine links
  and is weighed. Its end is a line of the day's file, as
  `{"at": "2026-12-16T09:00:00Z", "machine": "skiff", "word":
  "armed", "start": "osprey", "ended": "started"}`: `ended` is
  `started`, `{"not_ours": WHY}` or `{"refused": WORDS}`. A
  machine made beside the book that its provider started is
  dialled by the node itself as the start ends, where it waited
  on whoever writes the node's `--vias-file`: the node keeps the
  way to it, its provider's program and the place the arming
  file says, as a line of the file `started` of that folder, a
  file as `--vias-file` names one, under a note of the machine
  and the second (`# osprey 1797565921`), and it follows that
  file beside `--vias-file`, the two read as one: a line both
  name is dialled once, and its link ends once neither names
  it. Of its own file it follows a way only where the arming
  file bears it out, read anew each time the file is: the note
  above the way names a machine that file names beside the
  book, at the place the way leads to, or, while that file names
  a mark, a machine no line of it names, to whatever place the
  way leads. Any other way is no line
  of the file, and the log says once where it led. A line is
  written as a start ends well and at no other time. It goes
  at the look that finds its machine in the file
  `stopped`, or read stopped on a word its way in said after
  the line's second, or that the arming file doesn't name while
  it names no mark, or that its provider's last answer left out
  of the places that bear the mark and that doesn't say itself,
  as one released, or held by the book: so a machine a hand stops
  stays dialled until its record reads stopped, and a line goes
  up to a look after its machine did. A look writes the file only
  where a line goes, and the file keeps 128 machines at the most,
  the first started let go past that. The file is followed only
  where the folder is there as the node begins, so a node that
  has kept no look follows it from its next start; and
  until its first line is laid the node's log says once that
  it can't be read, as of any such file that isn't there. How
  long each stop and each start it asked took, a start's through
  to the machine's first run or session, is a line of its
  timings, which `mycelium timings` reads. A
  machine it stopped that says itself now was started by another
  and is kept as stopped no longer. It makes no machine: where
  none the arming file names is stopped, a watch that would
  start one is only said, and a new machine is made by whoever
  asks one. Between two looks, a node armed and the one to act
  at its last reads the realm's balance each five seconds too,
  and where two readings together say one more it asks stopped
  machines started at once, not waiting for its watch to hold
  that: as many as the reading says the realm is short, one
  where it says no count, less the starts it asked so that are
  out. A placer's word counts once toward the two: a reading
  that sums a word the last counted reading held, said at the
  same time, adds nothing, so one pass of a placer's figures,
  read each five seconds, starts no machine, and the second
  reading is the first to sum that placer's next word. The
  words are those of the machines that made the sum which hold
  a run unplaced or whose list is short of a machine. A reading
  that sums none is counted each time. The machines are those a
  look would start, the last
  stopped first, and one it stopped a second ago is among them:
  only a stop still under way holds a start of its machine
  back. Such a start is out from its asking until the machine
  is weighed among those that say their figures and its own
  record says a session there would lack nothing, ten minutes
  at the most, and one its provider didn't start is asked again
  no sooner than twenty minutes on. Its end is a line as a
  look's start is, and its log says it was at need. A look
  begins no start while one of these is out, and these begin
  none inside ten minutes of a look's start that ended well.
  A machine is filled at each let-in of its link, where root's
  third file says how: a machine that boots keeps its disks and
  loses the sign-ins a session there needs, whoever booted it,
  and the one thing every boot ends in is its link let in
  again. The node whose look is the one to act reads its own
  store, at each look and each reading between two, for the
  machines the arming file names, the makes of its own book and
  the machines the fourth file names, as that file reads at each
  look, and for no other, whatever name a link says. A let-in
  counts
  where the store says a link with that name was let in since
  this node began, by a key or a dial that proved the name: a
  link let in on its hello's word alone runs nothing. The node
  then runs the program once for that let-in, given five
  minutes, as `PROGRAM MACHINE`. It fills one machine at a time
  for the whole node, the first let in first, and a machine let
  in anew while it waits is filled once, for its newest let-in.
  It fills none again inside two minutes of its last filling's
  end, however that ended, a let-in inside them waiting them
  out, and none while the node asks that machine's stop. Its
  end is a line of the
  day's file, as `{"at": "2026-12-16T09:00:00Z", "machine":
  "skiff", "word": "armed", "fill": "osprey", "ended":
  "filled"}`: `ended` is `filled`, `unlinked` or `{"unfilled":
  {"code": N, "said": WORDS}}`. `unlinked` is a start's alone:
  a machine the node started whose link is let in by no key or
  dial inside ten minutes of the start, for which no program is
  run. A program that ends badly is run again only at the
  machine's next let-in: a machine left unfilled says what it
  lacks in its own record, and its keeper fills it. A node
  started again holds nothing of what it filled, and fills each
  machine once more as its links are let in anew, so the
  program is to end at once where a boot was filled already.
  Known of the start at need: two readings, five seconds apart
  where no placer's word is summed, may say one more of a
  moment a third would take back, and the machine so started is
  paid for until a stop's twenty quiet minutes pass; a start
  for a placer's word waits for that placer's next word, and a
  placer that says one pass under two times is counted twice;
  a machine whose node says nothing of what a session there
  would lack is out the whole ten minutes; and
  a machine is filled only where root laid the third
  file. Known of the fourth file: a name in it hands what the
  program lays, sign-ins among it, to whatever proves that name
  at a let-in, so whoever lays the file holds its names to
  machines that run; and a file taken away and laid again
  across a look has each machine it names filled once more.
  Known of the start: its
  watch names no machine to start, so the last stopped is
  started whatever its size; a machine a person stopped by hand
  and means to keep stopped is started all the same while the
  arming file names it, twenty minutes on at the soonest, so
  it is cordoned outright first, which any session of the
  node's account can undo in the record, or its line is taken
  out of that file, which only root can put back; a machine
  passed over as cordoned is passed in silence, no line
  saying why a need starts nothing; one the node stopped whose
  record is gone or declares nothing is started though the
  taints file cordons it; a machine whose way
  in says nothing of its provider reads out of reach, not
  stopped, and is started only if the node stopped it itself;
  a machine a person started and
  stopped again since stays the node's to start until it is seen
  up; a machine made beside the book is asked started and not
  waited for, and what its maker lays on a machine once it
  answers is the maker's to lay; and the file is the node's own
  state, so who writes there chooses among the machines root
  armed it for, and no others. Known of it:
  the machine is judged by the record it
  last said and by no ask it answers in the act, so work another
  machine lands on it in the minutes between is cut by a stop that
  keeps its disk, as is a session the node carries on off its own
  machine, whose landing machine nothing keeps between the telling
  and the leaving; what keeps both machines of a carry the node
  asked is in its memory alone, so a node started again in the
  carry weighs neither by it; an armed node says `looked` and no
  more yet,
  so it stands back for a node before it by name that only looks
  dry; a machine stopped so comes back by a start its provider is
  asked, with whatever its maker lays on a machine once it
  answers still to lay; a machine that holds a timed job, or a
  program its node holds parked, and no session reads as empty,
  so one kept for such work is named in no arming file; a make of
  the book is stopped as the asker its book says, the person
  where they asked it; and on a machine whose sessions hold root
  the file is any session's to lay, so no such machine's node is
  to be armed by it. Known of an emptying: the cordon is advice
  and refuses nothing, through the emptying too, so work only the
  machine fits, a run that names it and work a session there asks
  of its own node still land on it, and a run laid there between
  the record that said none in hand and the stop runs beside the
  emptying or is cut by the stop; the machine's own node reads no
  cordon of itself; a node from before the word `cordons`, and a
  placer that reads no mark, send it work as before; a node
  believes another's `cordons` only once it has seen that node's
  `looked` change, and for three minutes after the last change it
  saw; a node that stands back, as for one before it by name,
  keeps the cordon it laid until its own watch turns; the cordon
  and the
  machines emptied are in the node's memory alone, so a node
  started again ends the program where it stood, forgets both,
  and the machine takes work until its watch names it anew; a
  machine's sessions are sent to one landing a run, and another
  is asked in the same emptying only for those refused for how
  many hyphae the machine sent that landing on its own word, so a
  landing that fills or goes for any other reason leaves the rest
  where they are until the machine is emptied again; the machine
  counts every carry its record holds, so a landing full at one
  emptying is full at a later one too, whose first run is
  refused there again before the emptying moves on; a machine
  emptied whose sessions were handed on waits cordoned until
  what the node keeps of each handing passes, an hour and a half
  at the most, and is then left up; a carry on its way is known
  by what this node keeps of it and by no ask of the carry
  itself; what stayed is read from the node's own state folder
  alone, so a path an emptying by hand kept elsewhere holds no
  machine up; the program runs as the node's user from the path
  root's file names, so that file is to name one no session can
  write; a machine that says nothing of itself reads out of
  reach while it is cordoned, so it is weighed in no pack and
  never emptied, and waits cordoned until its watch turns; a
  machine cordoned that nothing is on by the time it says
  no run has the program run all the same, which then moves
  nothing; and the program is told no file of the sessions the
  person typed to, so those are asked in no later turn than the
  rest.
  A node that looks asks for its own machine to be stopped where
  root armed it for that, by a file of its own at
  `/etc/mycelium/stops-itself`, held as the arming file is. It
  reads `stops-itself` on its first line and then a machine's
  name a line, and arms the node only where a line is its own
  machine's name, so one file may lie alike on many machines: the
  word alone arms none, where there is no file it is off, and
  anything else is a file not taken, which is off too. It arms no
  node to stop another machine, and a node it arms says `"armed":
  false` still. At a look whose `would` is to stop the node's own
  machine, whether or not it `acts`, the node judges: it asks so
  where its own record, measured then, and what it holds of its
  machine say nothing is there, weighed as a stop another node
  asks weighs a machine; where that record carries no taint that
  says never, but for those that keep sessions off it and no
  run, which a machine that takes runs alone carries for good:
  what it says a session started there would lack, and one it
  declares under the key `runs-alone`; and where it saw no other
  machine of the realm go
  down inside the last twenty minutes, taking work at one look and
  not at the next, so one goes at a time. It keeps a line of the
  day's file, as `{"at": "2026-12-16T09:00:00Z", "machine":
  "skiff", "word": "stops-itself", "stops_itself": "asked"}`, and
  then lays one request, `stops-itself/request` in its state
  folder, in a folder it makes for its own user alone: one line,
  `stops-itself MACHINE SECOND WHY`, the second that of the look
  that decided, written beside it and put in its place whole. That
  is all it does: it powers nothing off, root reads the request
  and takes it away, and the node reads nothing root says back.
  `stops_itself` is else `{"kept": NAMES}` with what keeps the
  machine up, `{"waits": MACHINE}` with the one that went down, or
  `{"unlaid": WHY}` where the request couldn't be laid, as where
  its line isn't kept. A judging, however it ended, is made again
  no sooner than twenty minutes on. The log says once, as it
  changes, that root's file arms the node, that it doesn't name
  this machine, why it isn't taken and that none arms it any more,
  and a line at each judging. Known of it: whoever can write the
  node's state folder can lay a request, so a machine that
  sessions run on is not one to arm so; what runs on the machine
  beside the node, as a timed job, is root's to weigh as it reads
  the request, and the node weighs none of it; a machine out of
  reach for one look holds every node that saw it from asking for
  twenty minutes; two nodes that judge inside one minute see
  neither go down, and both may ask; a node armed to stop the same
  machine may ask its provider to stop it too; and a machine so
  stopped comes back only by a node armed to start it.
  A machine a keeper lists to place runs on ends by its keeper's
  word and by no look, since the realm's pack says one fewer of
  none while the realm is short. Root's file may hold one line
  more, `released PATH`, a path from the root, which names where
  that word lies; `released` alone on a line is a machine's line
  as any, two such lines are a file not taken, and a node from
  before this takes a file that holds one as not taken. Where the
  file names the node's own machine and that place, the node
  reads the file and the place each 30 s, whether or not it
  looks; a file that names no place has it read nothing more and
  weigh nothing. Its keeper released it where a plain file lies
  there, opened past no link, of 4,096 bytes at the most, whose
  first line reads `released MACHINE` with the node's own
  machine: the node reads nothing else of it and holds it to no
  owner, and who laid the word, how old it is and whether its
  keeper lists the machine again are root's to judge as it reads
  the request.
  A machine that takes runs is kept off the sessions' list by a
  taint that refuses for good, which keeps a machine up at a
  look. So a file that names a place may hold lines that read
  `tolerates KEY` too, a line a key: a taint the machine declares
  under a key the file tolerates doesn't keep it up once its
  keeper released it; every other that refuses work for good
  does, and a look weighs each as it did. `tolerates` alone on a
  line is a machine's line as any, a file that tolerates a taint
  and names no place is not taken, and a node from before this
  takes a file that holds such a line as not taken.
  Once the word has lain as it is and nothing has been on the
  machine for 300 s together, weighed as at a look, the node
  keeps a line in a day's file beside its request, in
  `stops-itself/` of its state folder, the line a look's asking
  keeps with `"released": true`, and after that lays the request,
  whose why reads `its keeper released it and nothing is on it`.
  Anything on the machine, a word gone and a word that reads
  otherwise each begin the 300 s again, and so does a node that
  begins again, since the count is in memory alone; its keeper
  takes a release back by taking the word away. It asks again no
  sooner than twenty minutes on, and its log says once, as each
  changes, where the word lies and which taints the file
  tolerates, that its keeper released it, why
  a word isn't taken, that it is gone and what keeps the machine
  up. Known of it: whoever may write where the word lies can
  have the node ask, and no more than ask; and the node asks
  between 300 and 330 s after the word, by its 30 s.
  A
  `pack` this build can't read, as one a later build wrote, reads as
  none, and the rest of its line stands.
  `--follow` reads
  each minute, a minute after the reading before began however long
  that took, says the flags seen in most of the last ten, and keeps
  each reading as a JSON line in the state folder's `balance`, one file
  a day, and the latest whole in `now.json` beside them, written and
  renamed into place, for a node to serve as a kind. `--hours N` reads
  those kept lines back rather than a node, and says what the machines
  that cost money carried over the last N hours: the mean of what each
  reading said, the share of their cores busy over the whole stretch,
  the reading with the most cores busy and, as `needed`, the reading
  that needed the most cores, those taken and those held unplaced
  together, in a line or with `-o json` as one JSON line. Its
  sessions are a least where a machine that took work didn't say how
  many it held. Only readings that say it count,
  and where none of the stretch does it fails, naming `--follow`, so a
  unit sending the figure each hour fails aloud rather than say an idle
  hour. The lines are those of the machine asked: one that runs no
  `--follow` keeps none, so the figure is asked where it runs.
- `mycelium node --eases` has the node say what its machine would do to
  ease itself while over its limits: put its waiting sessions to sleep
  while short of memory, and while another has room, carry one to the
  person's ground in the cloud or a worker that takes carries and
  that `--eases-onto` names, never to one of their other machines,
  each choice a line in the state folder's `eases`, one file a day. It
  does none of it yet; PROTOCOL.md says how it chooses.
- `mycelium timings` says how long the carries, resumes and forks this
  machine kept over the last day took, and each start and stop of a
  machine its node asked (`--hours` for more), as one JSON
  line: for each act, how many there were and how many failed, the
  middle, the ninetieth and the worst of the whole and of each step, and
  the slowest step. PROTOCOL.md says what each line in its `timings`
  folder holds. With `--moves` it says the moves of those hours
  instead, each a session carried from one machine to another, from
  the carries this machine kept and those the machines it made laid
  for it: one line of how many there were, how many software began,
  the middle and the slowest with its slowest step, and how many
  landed whole, then a line a move; nothing where there were none.
  A session on a worker machine, whose own folders hold none, asks
  its node at the worker socket, which asks the machine that made
  it and prints that machine's lines; where that machine can't be
  asked it prints its own node's and says so in one sentence beside
  them.
- `mycelium placements` judges in hindsight how well this node placed
  work over the last hour (`--hours` for more), from the placements it
  kept and the balance kept beside them, as one JSON line: each start
  whose machine, a minute on, carried more than another it could have
  gone to with room, by more than the dead band; each herd of three or
  more starts onto one machine within a minute while another had more
  headroom; how many cores each busy session used on each machine, in
  the middle and at the high; and flags for regrets past a tenth and for
  herds. Another machine could have taken a start only where it met
  the work's preferences as well as the one chosen, earliest most,
  and its work disk, filling, hadn't ordered it after. A
  start onto a rented machine being filled tightest first passed
  the roomier ones on purpose, so it
  is neither: those are counted apart,
  with each whose room was over a minute on and a flag past a tenth of
  them. `--replay WEIGHTS.json` places each kept start again under
  other weights, any left out taking the starting ones and any it
  doesn't know, or that isn't a number,
  refused by name, keeping the kept
  choice wherever those weights would have drawn it too, and says which
  starts they would have placed elsewhere and hindsight on both. The
  readings carry the work where it was kept, so a set that changes much
  is flattered, and the count of changes says by how far. Every other
  kept answer, an ask of where or a run, is answered again too, and
  counted with those that would have differed, but only starts are
  judged. An answer that was no start and was weighed filling no room,
  as every run is, is answered again filling none, by the other weights
  given. An answer today's rules wouldn't give under the weights that
  gave it, as work on a worker that didn't name it, is counted as stale
  and left as it was, so a rule's change isn't read as the weights'.
- `mycelium vita` says whether the swarm is well, as one count read
  from the node's own records in one ask: its cells alive and how each
  stands, a cell whose record says it stuck, by its node's word or
  its own, counted as stuck; the sessions
  that ended in the last day by how the node saw each end; the
  questions unanswered and the oldest; what the cells sent this hour
  and how much of it the busiest five did; the receptors feeding,
  silent, off and failing; what is for you; what landed in the last
  day; and the same rows for each web of cells the node says is woven.
  It is not well while a cell is stuck or out of reach or a receptor
  is failing, and well only once all three were read. A cell that
  went out of reach in the last three minutes, by the time its
  record says it went, is counted as lately out of reach and isn't
  wrong yet, since a node that begins again holds every other
  machine's cells so until its links stand; one whose record says no
  time is wrong at once. A number no
  record says is `not read` with why, and null in the one line `-o
  json` prints (`"schema": "mycelium.vita/1"`), never 0: a need put
  or taken and a cell overloaded are so today, and a node keeps the
  ends and landings of its own machine's sessions alone, so those
  rows name the machine and how many others hold cells. How the
  realm's sessions ended is read from no node: the `necromass` row
  counts, from the humus beside this machine's state (or the folder
  `--humus` names), each session that ended in the last day once, by
  the last line its machine's necromass left of it: a septum,
  landed, autolysis, ended by tending, lost, dieback or not said,
  on however many machines' lines this one holds. A machine that
  keeps no humus says so. Counting
  afresh costs the node a list of every cell, so a surface never does
  it: `mycelium vita --follow`, which each machine runs as a service,
  counts each minute and keeps the latest whole where the home
  realm's node serves it as the kind `vita`, one small record at any
  number of cells, and each count a line of its day (UTC) beside it,
  with how long it took to count and what the node served before it.
  Each thing wrong in a count kept says how many kept minutes running
  it has stood (`minutes`), going on from the count kept before, so a
  surface tells a wrong that lasts from one gone at the next count; a
  minute with no count neither adds to that nor ends it, and carries
  what stood before it as `stood`. A count read afresh says none.
  Fourteen days' lines stay: an older day's file goes as the first
  count of a new day is kept.
  A minute the node gave it no count, as one too busy to answer in
  four seconds, is kept as a count of no numbers that says why, so
  the latest never says an older minute as now.
  `mycelium vita --kept` says the count the node serves, as a surface
  reads it, and `mycelium vita --day 2026-12-16` says how that day's
  counts went from the lines alone (`"schema":
  "mycelium.vita.day/1"`): the minutes read, how often the swarm was
  well and how often the node gave no answer, the
  slowest count and the slowest answer against two
  seconds, how often the node served a count that wasn't the last
  kept, and which numbers no record said all day.
- `mycelium unanswered` shows what holds the mesh up, oldest first:
  each question of the last two hours still waiting on a peer it was
  put to, with who asks whom and how long it has waited, and each hold
  still standing, with until when, each with its id and how it opens.
  It draws text into a pipe too, as `swarm` and `forage` do, each time
  there with its date and zone so a kept copy still says when, as
  every page drawn into a pipe says its times; a script reading the
  JSON lines it once printed asks for them with `-o json`, which prints
  each whole as a JSON line. `mycelium said` prints what you said to
  sessions through this machine, with when each was taken up and
  answered. On a worker machine, where a session has no node's socket,
  `unanswered`, `forage` and `messages` ask the worker socket it is
  told for what that machine's node holds, and no other machine: a hold
  its node started looser than strict reads them, every session's among
  them, and a strict one is refused, since what a strict session
  reads, a stranger's text may ask it to say; its refusal ends by
  saying whom to tell what the work needs: the cell that started the
  session, or you where none did.
- `mycelium swarm` shows the realm's teams in a terminal, nested as
  they are and those needing you first, with how many of each one's
  sessions need you, are stuck, move or wait; `mycelium swarm <TEAM>`
  shows one team's sessions and where it meets the others, and
  `--json` prints each team's record.
- `mycelium networks` draws the realm's networks as a tree under their
  shapes (orchestrations, projects, repositories, trees two cells or
  more held at once while one still does, groups and the machines),
  with how many of each one's sessions need you, are stuck, move, wait
  or lie dormant;
  `--cells` puts each network's sessions under it, and
  `mycelium networks <NAME>` draws one with its cells.
  `mycelium cells` lists every session worst first, then the machines
  and the builders, and `mycelium cells <NAME>` says what one is, which
  networks it joined and the trees it holds alone. A long list folds,
  so a realm of thousands of sessions still fits a screen: the
  worrying first, then the busiest few, then one row
  counting the rest; `--all` unfolds it, and a name opens any one.
  Where more than one living session works on one hypha, each is
  drawn by what it says it works on, or by its title and the cell
  that started it, so the list tells them apart.
  `mycelium cells --standing needs-you,stuck` lists only the cells
  standing so. Into a pipe, as `watch` and `less` read it, swarm's,
  networks' and cells' tables, and machines' asked for with `-o
  text`, are drawn whole: nothing is
  cut, every column is there, and each is as wide as what is in it.
  A row whose name would push its counts past 80 columns, or a cell's
  past 48 before its doing, runs on alone and sets them on the next
  line, under their column, rather than moving every row's, so a
  `grep` for such a row wants `-A1` to see its counts. `watch` and
  `less` wrap a line wider than the terminal unless told not to, so a
  row stays one line under `watch -w` and `less -S`.
  `-w` on either draws it again in place every two
  seconds, as it changes, until stopped. Both print JSON lines with
  `-o json`, networks first,
  then cells, then what the cells did, the model a page draws the
  mycelium from: a session's cell also says its id, what it asks, its
  repository, the folder it works in as `cwd`, its plan's next line and
  last choice as `plan`, its usage today and the orchestrations it
  leads, and each `event` line says a cell's commit, push, change
  proposed or merged, or stage moved, newest
  first. `mycelium networks -o json --counts`
  prints the networks alone, a summary for an agent to read. On a
  worker machine, where a session has no
  node's socket, both read through the
  worker socket it is told: the realm's where its hold may read the
  realm, and its own machine's alone, saying so, where it may not.
  A read that prints only JSON lines, as `sessions`, `holds`,
  `messages` and `watch` do, takes `-o json` too and prints what it
  prints without, so a line written for one read runs on another;
  and `send`, `messages` and `watch` take a group as the mesh writes
  it, `@4UHC5Q` or `#quest/4uhc5q`, beside the node's `peer.4uhc5q`
  and `quest.4uhc5q`.
- A receptor senses one outside source for its person, such as Slack,
  intake only, and says how it stands with `mycelium receptors say`:
  counts and times, and of what it read only the names below. The
  node judges each,
  marking one whose process is gone `off` and one fallen late
  `failing`, and the networks draw it as a cell of its source's
  `outside` network, beyond the machines; `mycelium cells` lists each
  with what it brought in today. GitHub may also name the changes
  asking the person's review, as `owner/name#N`, and calls the events
  whose summary is written, by id alone, in a second file the node
  never serves. When the node starts with a stimuli table (`--stimuli`)
  naming that source, it tells each to the live sessions on its
  machine whose quest, of the node's realm, claims it and lists them.
  `mycelium receptors wants SOURCE` prints what the machine's cells
  want read of a source such as `changes`, a unit a line and nothing
  of which cell wants it, so a receptor reads once for them all.
  `mycelium receptors found SOURCE` takes what it read, a line a
  unit, and the node tells each cell what moved of what it senses;
  `mycelium sensed --cell ADDRESS` prints what a cell was told, to
  that cell and to the person's own login alone, so no cell reads the
  source itself, and with `--wait SECONDS` waits for something of the
  cell's to move. On a worker machine,
  where the reader and every lane run as
  one account with no node's socket, each of the three asks the worker
  socket it is told (`MYCELIUM_WORKER_SOCKET`, where `MYCELIUM_REALM`
  names the realm asked of), which answers them only where the node
  was started with `--worker-senses`, and what a reader says there is
  told as that account's word, a pointer and never proof. None of
  them waits on a node without end, however little at a time it
  answers, nor reads an answer without end, and what the asker's own
  account put where the node's socket would stand is passed over for
  another account's worker socket, since no node on a worker machine is
  a lane's. `mycelium senseable --session ADDRESS` prints what may be
  sensed on the machine: each source, the shapes a unit of it takes,
  each field and what it holds, and the units open to the session
  that asks, so a source a machine's table comes to say is one every
  session there can find. It asks the worker socket on a worker
  machine too, which answers it however the node was started.
- `mycelium forage` says what each cell is for: its purpose, the first
  sentence of its quest's Summary, and each of its plans, research and
  reports with its stage and how many steps are ticked. The cells
  that wait on the person come first, each purpose takes two lines at
  most, and closed documents are counted rather than listed. Named by
  its address or its hypha's id, it says one cell's, its purpose as
  far as its node read it and every document listed, as it says every
  cell's into a pipe; `-o json` prints a JSON line each, whole.
  Each node serves its own cells' forages as the `forage` kind, read
  from its quest store as it changes.
- `mycelium hyphae list` says the quests this machine's node holds, a
  row each with its id, status, priority
  and title: on a worker machine a page
  at a time, with how many more there are and the `--after` that asks
  on, and on any other machine every quest in one. Such a machine's node
  that is still at its first look at its store lists none, where a
  worker machine's says to ask again.
  `mycelium hyphae show ID` says one quest's record, whether the node
  shares it, and each document
  it names with its size, and `mycelium hyphae show ID DOCUMENT`
  prints one of them whole. `mycelium hyphae show ID --open` says
  what the quest leaves open, for a cell that has none of its files:
  each document's stage and the first line of each unticked item,
  the README's Summary, and the sessions working on it. On a worker
  machine, where the machine it hangs from gives no answer, it is
  read from a copy: that of the one machine a line of the worker
  machine's keys says keeps copies, or, where no line says so, the
  worker machine's own or a machine's beside it. It then says so
  first: whose copy, how new, and that who works on it is said only
  as that machine knows.
  `mycelium
  hyphae show MACHINE cells` says how each cell of a machine stands,
  as the node that holds its own word says it, for a cell that can't
  read them: its state, when its last turn ended, and of a cell on
  the answering machine whether it still holds a process and how
  much memory. Each reads
  what the node answers and
  never a quest store, so a document its node keeps isn't read, and
  why is said: its hypha is marked to keep its documents home, it
  holds something shaped like a token, or it is longer than an answer
  may be. On a worker machine, where a
  session has no node's socket, each asks
  the worker socket it is told (`MYCELIUM_WORKER_SOCKET`). A node has
  30 seconds to answer, each piece of a machine's list within that,
  and a worker machine's 110 for one quest or a document of one, since
  it may ask the machine it hangs from. A
  quest a worker machine's node read from
  another machine says which: `list` prints those under the quests
  the node holds, each row opening with the machine it was last read
  from, `show ID` says `read from` and the machine on its first
  line, and a document read so is said on stderr to be that
  machine's copy. One read of what the worker machine's own node
  kept, the machine it hangs from giving no answer, says in both
  that it is this machine's copy, how new, and which machine gave
  no answer. Those lines are for a person; a program asks for
  JSON. `-o json`
  prints the node's answer in one line, each field as it gave it:
  `{"records", "more"}` for a list and `{"record", "document"}` for a
  quest, with `document` only where one was asked for, a kept one
  among them and no failure; on a worker machine a list's first page
  says `elsewhere` too where its node read any, each quest read from
  another machine as `{"from", "record"}`, and a quest read so says
  `from`; and it says `copies` where its node counted any read
  answered from a copy or refused for want of one, with `since`,
  when the count began, where the node keeps it past its own end,
  which `list` says in its last line. To a
  terminal a document is shown with what would steer it escaped;
  into a pipe, and as JSON, it is whole.
- `mycelium swarm say <NAME> <WORDS>` says something as the person to
  a team, which its lead hears, or to one session;
  `mycelium swarm pause|resume <NAME>` pauses or resumes every session
  of a team and the teams within it, or one session, and says back who
  was told.
- `mycelium web <QUEST> say|tie|settle` speaks in a quest's web, the
  murmurs and ties its sessions share: each machine appends to its own
  file in the quest's `web` scratch folder, which a share carries like
  any other, and `mycelium web <QUEST> fold --into <FILE>` folds every
  machine's into what the web says now, for a page to read. The node
  serves each murmur this machine's cells said in the last day as a
  `murmur` record, newest first, for a page to watch.
- The node serves who talks with whom as the `tie` kind: a record for
  each pair of cells that talked in the last day, with its messages
  this hour and today, their intents, its groups and a strength that
  halves every two hours, and one for each cell's own talk. They are
  made from who sent each message, when and where, never its words.

[PROTOCOL.md](PROTOCOL.md) says how,
and what comes next: shared scratch,
the node's own log, connections of its own and providers for machines
such as hosted sandboxes.

## Running It

```sh
# On each machine the node reaches, only the command is needed.
# On the machine that dials:
mycelium --realm work node --ssh jsama@192.0.2.32

# Then, on either machine, share a quest with every machine it links:
mycelium --realm work share QEST-20261013-4UHC5Q

# Hold a session, close its window, and take it up again elsewhere:
mycelium --realm work holds add -- pi
mycelium --realm work holds
mycelium --realm work holds 5b992038 attach
```

Bare `mycelium` prints its help, every command under a heading, and so
does a command typed with none of those under it; each command's
`--help` says what it does in a line and gives an example to type.
A program reads the same help as one line of JSON, the terminal
kit's `help/1`, by `--format json` or `--json` beside the `--help`.

## Lineage

An earlier experiment of the same name proved the concept on NATS. This
core keeps the concept and none of the code.
