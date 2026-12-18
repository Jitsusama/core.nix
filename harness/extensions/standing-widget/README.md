# Standing Widget

Pins three lines above a session's input: what last landed, what it
does now and what it waits on, each with the time it was said.

## Why It Exists

On 1 December at 22:56 Joel asked a session "where are we at?" for the
twentieth time in a fortnight, at its window. Sessions had been asked
to keep their standing as the last thing on screen, and it failed
three times for one cause: the next mesh note or short turn printed
below it and scrolled it away. A row above the input is where nothing
scrolls it.

By 4 December he had asked it twenty-six times. The strip answers a
person looking at the window, and two things it didn't answer. A
person back after hours reads the reply to what they typed, which
took their line as the whole of the matter. And a strip is only as
true as its last call: a session that merged a change and went on
left Landed naming the change before.

## What It Does

- The `standing` tool takes `landed`, `now` and `waitingOn`, each a few
  plain words. A line given is stamped with the time; a line given as
  empty is cleared; a line left out stays as it was, time and all.
- The strip shows only the lines said, one row each, led by a mark and
  name in its kind's colour, the time muted, cut to the width rather
  than wrapped. A time from another day says its weekday. The
  strip's times are read as a clock in the person's zone reads them
  where the session's start names one in `PI_PERSON_ZONE`, as a start
  on a cloud room does, whose own clock runs in UTC; with none named,
  or a name that is no zone, the machine's clock is read. What a
  session is told of its lines' times stays on the machine's clock,
  as every other time in its context is.
- The Landed row also counts by itself (`count.ts`): "3 of 5 on
  main, last 14:02", of the changes the session's hypha proposed,
  before what the session last said landed. The row was only a
  session's words, so it stood still between its turns and said
  nothing of a change a queue or another session merged. The mesh
  keeps how each change a hypha proposed stands on its host
  (`lib/mesh/looks/own-landed.ts`), and the strip reads that record
  each half minute on a clock of its own, so the row moves in a
  window whose session is doing nothing. The changes the hypha's
  sessions proposed on other machines are among them, where those
  machines wrote them beside the hypha's record
  (`lib/mesh/looks/changes-shared.ts`). A change a carry brought
  with its session stands as those machines said until its host
  answers here (`lib/mesh/looks/as-left.ts`), so a session arrives
  to the count it left. A change closed unmerged is
  in neither figure, and one merged beneath another change counts
  as proposed until the change it went into, among the hypha's own,
  reaches trunk. What the count doesn't know it says: "last seen
  14:02" where a host gave no time for the newest, "1 merged beneath
  another" of one whose way to trunk isn't known, "2 not yet read"
  of changes no host was asked of yet, "1 unanswered" of one its
  host gave no answer for, and "read 13:40" once the open ones were
  last read more than twenty minutes ago. A record that can't be
  read leaves the count as it stood, rather than showing none. A
  session on no hypha, or whose hypha proposed nothing, shows the
  row as before, and the `standing` tool's answer says the count is
  there, so a session knows what its person sees.
- The strip also says the whole of the session's hypha by itself
  (`whole.ts`), read as the session starts and each five minutes
  after. In the fortnight to 18 December Joel typed twelve lines
  asking a cell where it stood, nine of them worded "where are we"
  or "where things stand", each at a window whose strip showed a Now
  line and a wait: a session's lines say its last step, and he asked
  for the whole, which its records hold.
  - The count says how far the changes on trunk came against the
    machines he works at, after when the last landed: "1 of 2 on
    main, last 14:02, 1 not on your machines yet", then "on your
    machines" or "all on your machines" once the build furthest
    behind holds every one, and "2 on your machines" while another
    is not known. A landing no machine's build can be held against
    is said as nothing, never as not there, so the count reads as
    before on a machine whose node says no build. Where a build's
    point of a trunk isn't kept, its host is asked, and the read
    after says what it answered.
  - A last row, Open, muted and with no time, says what the hypha's
    record holds open as the seal counts it: "3 plan items, 2 hyphae
    under it, 1 waiting on you". Its open changes are the count's to
    say, a kind that can't be read is left out, and the row is not
    drawn where none of the three holds anything. It shows in a
    window whose session said nothing and proposed nothing.
  - It is not in the `standing` tool's answer: the session reads
    the same counts in its own reading, below.
- The answer to a call that says a landing ends with the session's
  own reading (`reading.ts`): a few fixed sentences of counts about
  its own record, under the header every automated turn takes. On 13
  and 14 December four cells closed with something the person had
  asked for undelivered, each taking its merge for done; a session
  that sees, as it says a landing, what its hypha still holds open
  and that no landing is known to have reached him has what it needs
  not to. It says who the hypha's record names as asker, how many
  things the hypha holds open as the seal counts them (its plan's
  unchecked items, the hyphae under it still live, its open changes,
  its changes merged and not on a machine of the person's, and what
  it has waiting on the person), how many of its own changes
  that record says are on trunk since its mission was stated, what
  the hypha spent in seven days, the mission, and the questions put
  to the session and unanswered (`lib/mesh/own-record.ts` counts
  them, `lib/mesh/own-reading.ts` words them).
  - It is a mirror: no sentence asks, advises or names a way out, no
    model writes it and no word the session read goes in it. Nothing
    acts on it.
  - It rides the tool's answer and nothing else, so it starts no
    turn, goes through no inbox and reaches no person: the strip and
    the call's row show none of it.
  - It is said again only where a count moved since the one before,
    or where fewer of its landings are not known than that one said,
    since a landing known as not reached asks something else of a
    cell than one not known and moves no other count (the line keeps
    how many are not known as `not_known`; a rise moves nothing).
    It is said not at all where the mesh names no address for the
    session, where its record can't be counted, where its line couldn't be
    written, or where it isn't counted within two seconds: the call
    is answered all the same, and what is counted after that is
    neither said nor kept.
  - What the hypha spent is asked of whoever keeps the machine's
    ledger, over pi's bus (`lib/internal/session/quest-spent.ts`),
    once a count has moved, and waited on for at most four tenths of
    those two seconds. It is the ledger as its last pass left it, so
    it trails the newest turns. Where no ledger answers in time, or
    the ledger holds no turn of the hypha here in those seven days,
    as before the pass that reads the log a carry brought, the
    sentence is left out and the line keeps no amount: no spend is
    never said for spend not known. What was spent is no count the
    saying is compared by, since it moves with every turn.
  - Each saying is one line of this machine's record of readings, a
    file a UTC day under the state folder's `readings/`, which a
    measure reads, and one `own-reading` entry of the session's log,
    where the one before is read from after a start, a compaction or
    a rollover. A carry takes the log to another machine and leaves
    the record, so a session that starts where the record holds no
    line of its last reading writes it there again, unchanged, unless
    it is more than seven days old. The daily measure judges the
    day's lines against the bars the saying is held to
    (`scripts/readings-day.ts`) and writes the counts where a run
    from another machine reads them, so a machine's day is read with
    no session there asked.
  - The line keeps when the mission was stated as `mission_at`, the
    time the hypha's record holds, since a mission stated anew starts
    the count of landings again: the measure reads fewer landings as
    a loss only between two lines of one time. A line kept before the
    key, or of a hypha that states no mission, says none, and no
    saying is compared by it.
- The answer to any call also ends, where a sign holds, with the
  signs that the session's work has outgrown one cell (`outgrown.ts`).
  On 16 December Joel: «i am finding too much that we are still
  following a hub and spoke, and i have to tell cells to make cells.»
  The web's design named what a cell reads to know its purpose has
  outgrown it, and nothing counted it: of the 42 session logs one
  cloud machine held that day, 13 held four or more compactions, and
  nothing any of those sessions read said so. The block says, in fixed sentences only
  counts fill (`lib/mesh/outgrown.ts` holds the signs and the words):
  the compactions the session's log holds in the last day beside the
  landings its hypha's record holds in that day, the cells with a
  question put to it and unanswered, its plan's unchecked items and
  the live hyphae under its own, the cells it started in that day,
  the questions and findings put to it by address in the last hour
  with the cells that put them, and then the start rule whole and
  the tool that starts a cell.
  - Four signs, each a named number with its reason: three or more
    compactions in a day and more of them than landings; three or
    more cells with a question put to it unanswered in two hours;
    more than seven live hyphae under its own; fifteen or more
    questions and findings put to it by address in an hour by five
    cells or more. The last is not the second counted over an hour:
    a desk answers each ask as it comes, none waits behind it, and
    it is a funnel all the same, which spends its turns on answers.
    On 16 December eleven cells of one cloud machine were put that
    many in an hour; what many cells ask of one is that cell's own
    work to split.
    Nothing is told while none holds, and landings, live hyphae or
    asks that could not be read are said as not known and hold no
    sign. A count is said to six figures at the most, which no day
    reaches, so every sentence fits the block's fixed length; the
    record keeps each whole. The second, third and fourth are
    other cells' to move, by putting a question or filing a hypha
    under this one; cells are counted and not questions so that no
    one cell brings the block about alone. A cell is the address a
    question is signed with, so a peer that signs with two counts
    as two.
  - It is told the first time a sign holds, again once the session
    has compacted three times since (the sign anew, counted from the
    telling), and again where a sign holds that did not at the last
    telling; never because a count only grew, nor for a sign that
    went and came back. One compaction more was enough at first: on
    16 December a session on his laptop that compacted twice in 132
    seconds was told twice, and one on a cloud machine three times
    in its first two hours. Like the
    reading it is not told where the mesh names no address for the
    session, where its record can't be counted, where its line
    couldn't be written or where a wait on its count runs past two
    seconds. Only a wait is bounded so: the walk of the hyphae is the
    thread's own, at every `standing` call that is not a script's.
  - What the session does on reading it is the session's: nothing
    here starts a cell, and no cell stands anywhere to watch for the
    signs. It rides the tool's answer as a second part, through pi's
    `tool_result`, so the strip and the call's row show none of it,
    and a call a script made is told nothing.
  - Each telling is one line of this machine's record, a file a UTC
    day under the state folder's `outgrown/`, and one `outgrown-told`
    entry of the session's log. Each cell the session then starts
    is a `split` line beside it naming the telling it came after, and
    an `own-split` entry where the record kept the line: a measure
    counts the pairs, which are cells started on this sign with
    nobody's word. A start is a `mesh_sprout` answered, or a spawn
    that began a session, whichever hypha it loads, and neither
    reached, adopted nor reopened one, nor only printed its command
    (`lib/internal/quest/sessions/spawn-started.ts`), whose line says
    `by: spawn`: on his laptop a piece of a hypha's own goes by a
    spawn, and on 16 December a session there spawned twice after
    its telling while the record said it had started nothing. The
    start's answer is read as it passes, so the tool that starts a
    cell knows nothing of this.
  - What the record is worth to a measure: a telling's line was kept
    to be said, a moment before it was; a `split` line is a start
    asked and answered, and a start asked again under its name is
    answered again, so starts are counted by distinct `held`; and the
    file is one any session of the machine's account can write, as
    the record of readings is. An absent day's file is a machine of
    calm sessions or one whose record can't be written, and nothing
    here says which.
  - That record stays on the machine that told it, and home reads no
    other machine's. So each telling is also said once on pi's bus
    (`lib/internal/session/outgrown-told.ts`), its time and its signs
    and no count, and the mesh keeps the last in the session's
    presence as `outgrown`, which crosses every link. The harness of
    a cell the session starts reads it where that cell runs, and the
    hypha the cell makes says it as `split-told`
    (`extensions/quest-workflow/sessions/split-at-birth.ts`), in a
    folder home already keeps. A presence lost, as by a carry to
    another machine, says no telling until the next one.
  - A rollover, and the view a host keeps of a conversation, leave
    every compaction but the last behind, so each is also kept as an
    `own-compaction` entry, which both keep, and the count is of
    both, each once. A rollover also carries on under a new id, so
    the roll is asked to carry the ids the session has had and its
    day's compactions: a rolled session's own tellings and starts
    still count as its own. The session that carries on from a roll
    says so once in the fresh log, as an `own-roll` entry, and only
    that session takes the roll's ids for its own: a fork's log
    holds another session's entries, a roll's record among them, and
    is read as before. A session that rolled over before it ran this
    counts only what its log still holds, and a line of the record
    written before it says questions under `unanswered` and 0 for
    landings it couldn't read.

- A session at rest is told its flow (`flow.ts`), once it has been
  quiet for the stretch its mission sets with nothing holding it: a
  few fixed sentences saying how long nothing has been written to it,
  what holds it (none), which cells are live on its mission and what
  its hypha still holds open, under the header every automated turn
  takes (`lib/mesh/own-flow.ts`). Open is the seal's five kinds: a
  change merged and on no machine of the person's is one, held
  against the builds the realm's machines run as the node says them
  at the telling, and left out where no node answers. Joel, 16 December: a cell «naturally
  dies when that need's no longer there», and no cell kept to clear
  others should have to tell it. So its own process looks, every five
  minutes while it is idle, and says the reading as a turn the harness
  starts; the reading names `mesh_end` on the session's own address
  (mesh-workflow) as how it ends itself, and orders nothing.
  - Flow is read from the session's own log: the time of its newest
    message, a person's line, a peer's word or a turn of its own,
    never a note the harness keeps for itself. So a session that
    works is never told.
  - A parked session has no process to look, and idle sessions park
    within the half hour, so nearly every starving one is parked long
    before its stretch runs out: a day after the telling merged no
    cell on the person's desktop had been told. So a session keeps a
    will as it parks (`will.ts`, `lib/mesh/own-wake.ts`): the time
    its quiet will have run its stretch, as `wakes_at` in a file of
    its own under `fallow/wakes/`. It names none where the look would
    say nothing: held, paused, on no hypha, or on a mission that
    stands. Once that time has come, the look of any session awake on
    the machine asks the parked one's holder to wake it, the one
    whose time came first, no sooner than an hour after it parked,
    under the tellings' pace and at most 24 in a UTC day, since a
    wake is most often a turn on a whole context. Whoever wakes it
    carries out its own word, judges nothing and ends nothing; its
    own look tells it, at its first look, and it is not parked again
    before that. Each wake is a line (`kind: "wake"`, `why:
    "its-time"`). A session lets its will go as it starts, so it is
    woken once and never after something else woke it. A seat in a
    room names no file to be woken by, and only its node wakes it:
    so its will is kept as it is asked whether it may park, before
    its node is asked to mark the hold, and that ask names the time
    (`wakes_at` of `ParkOwn`, `lib/mesh/own-hold.ts`). Off a room
    the will is kept only as the park is said, and in a room an ask
    already refused keeps none: naming a time reads every hypha the
    machine holds, and a session due to park that something holds
    is asked every minute. Its node
    wakes it once at that time, under bounds of its own. The holder
    says nothing of why it starts a program, so a start there at or
    after the will's time is read as that wake; one something else
    made by then reads so too, and what it brought is flow.
    A boot ends every park, and with it the holder a look would
    ask, so a will names the boot it was kept in and is kept, past
    the day a will of a session gone is let go at, for as long as
    restore still offers its session back. That session's first
    start in a later boot, once its time has come, is the wake, on
    any machine: it looks at once, is not parked before it has, and
    what it is told ends by saying when the reading was due and by
    how much it is late, so it takes no stop of the machine for a
    quiet of its own. The will is spent by that start, so the wake
    is made once.
  - The stretch is a day, or the whole hours its hypha's README
    states as `fallow-after` (1 to 720), and none for a mission that
    stands by design, for a hypha that can't be read, or for a
    session on no hypha, which is most often a window the person
    opened. Each telling doubles the stretch before the next, until
    something from outside is written to the session: a person's
    line, or a message from the mesh or a background job.
  - Quiet is not starving: a wait it names, a row waiting on the
    person, a question put to it or one of its own unanswered, or a
    Waiting on line in its strip each hold it, and a rows file that
    can't be read counts as a row. A paused session is told nothing.
  - A machine leaves five minutes between two tellings, by a turn
    taken in the folder its sessions share: on 14 December one
    message woke ten quiet sessions at once and a desktop stalled
    seven seconds. None is told in the half hour after its pi began,
    as when a window is opened again.
  - A session that put its remains to its web (mesh-workflow's
    `mesh_end`) and had no answer in two hours is told so once, the
    same way, whatever its stretch, and that its next call puts them
    to the network as a need (`kind: "unanswered"`).
  - Each telling is one line of the machine's fallow record (`kind:
    "fallow"`), a file a UTC day under the state folder's `fallow/`,
    and none is said that the record doesn't hold. It is not named
    for what flows, since a flow is what a machine opens between two
    realms.

- The answer to a call that newly says a wait on one cell or machine
  for a merge ends with when that merge is the session's own to make
  (`roadOf` in `lib/mesh/waits-on-one.ts`): where the change is its
  own, by the rule on merging a change it put up itself, through the
  repository's own gate with `review_offer merge`. On 14 December
  Joel asked «why is there a merge machine? why can't every cell
  merge?», and in the seven days to 16 December the sessions of one
  cloud machine said 166 waits on a cell or machine for a merge and
  stood 118 hours in them, one strip saying «the merge is the
  orchestrator's to give» five times, for eighteen hours in all.
  - It is read from the line's words by the patterns that sort such
    waits for a count, and words can't tell whose change a merge is
    of. So it quotes the words it read, says when the merge is the
    session's rather than that it is, and ends by leaving the line as
    said where the wait is on another cell's change, a hold or the
    person's leave. The line is kept either way.
  - It is said once for a line: a call that says the same words again
    is answered without it.
  - It says nothing of a thing that names the person or a hold, of a
    wait on a program or a time, or of a cell named only by its
    address, which this reads no record to know. Nor of an act whose
    road isn't open to every cell yet (a cell's yes, a build laid on a
    machine, a read at home, a restart, a key), of a cell's read of a
    change, whose words named another kind of read in 13 of 22 lines
    read, or of who holds a thing, where the road is the need that
    may itself have named the cell.
  - It rides the tool's answer and nothing else, so it starts no turn
    and the strip and the call's row show none of it.
- A session held only by its own word is given a turn of its own
  (`still.ts`, `lib/mesh/still.ts`). The flow reading leaves alone a
  session that names a wait, and on 16 December a cell sat from 02:50Z
  to 06:25Z on a `Waiting:` line with work of its own queued, which
  only the person saw: «why does it look like you have been idling for
  hours?». That day the logs of twenty sessions on one cloud machine
  held twelve such rests of an hour or more, 32 hours in all. No cell
  watches for it. The same look asks, only where the flow reading says
  nothing and under its rest, its half hour after a start and its
  pace.
  - The sign is read from the session's own log and jobs: its last
    run ended on a `Waiting:` line an hour or more ago, and no
    background job of its own is out, which would wake it by ending.
    A peer's word or a time wakes nothing by itself.
  - The turn is fixed words but for the minutes and the session's own
    line: read whether what it waits on came, start something of its
    own that ends when it does, or take the next step or put the wait
    as a need. It tells no other cell and orders nothing.
  - It is given an hour on, then after twice the rest for each given
    in a row, three in a row at the most until something else is
    written to the session (news said to a group at large is not),
    counted from its log and never from the line's wording; six in a day for a cell by the record; none for a
    rest over a day old, which the flow reading tells.
  - A stop of the person's holds it, kept once, and the next look
    asks again; a paused session and one the mesh names no cell for
    are given none.
  - Each is kept in the mesh folder's record of strains under
    `strain/still/ADDRESS`: `stands` with the seconds rested, before
    the turn is asked, then `needed` naming the cell itself, or
    `unneeded` with why. None is asked that the record doesn't hold.
  - Not held: a parked session has no process to look; a run that
    ended on no marked line rests unseen (29 rests of an hour or more
    in the same logs); a job that never ends holds the turn back; a
    session that answers something every half hour never rests an
    hour; and each turn costs a turn of a long conversation.
- Each change is kept as a `standing` entry on the session, so a park,
  a rejoin or a reload, each of which starts the session again, shows
  the latest again. A session that never set it shows nothing.
- Each change, and each start, also says the strip whole over pi's
  bus (`lib/internal/session/strip.ts`), and the mesh keeps it in the
  session's presence. So whoever reads presences can read every
  window's three lines and their age without opening one, though
  nothing reads them yet: Joel had asked "where are we at" of three
  windows 28 to 34 times each in the fortnight to 5 December.
- It sits in the dock (`lib/ui/dock.ts`), which shares the rows above
  the input with a fleet's or a round's progress, and takes no keys.
- A line the person says after a stretch nobody attended has a note
  placed right behind it in what each request sends: answer what they
  said first, then say where things stand in three or four plain
  lines, with the strip's lines and their times handed in. Behind the
  line, never steered in beside it, so the two are read together
  however pi reads its steers (`lib/internal/session/said-behind.ts`);
  the line it stands behind is kept as a `standing-owed` entry, so a
  reload sends the same request again. A line typed into a run has
  job-workflow's answer-first note too, which stands nearest the line
  whichever is placed first; this one then asks for the standing after
  that one-line answer.
- A stretch is an hour since their last line here, or since the
  first message of a session they never spoke in, or ten minutes when
  a run went on with nobody attending. A run nobody's line started did
  when they were away as it began, went away during it or were away
  as it ended. A run their line started or was read into is theirs,
  away or not, since a line from the launcher ends no absence; it
  counts only when they left after that line. A run still under way
  when they speak into it is judged as far as it has got.
- On a cloud room only the hour counts. Its sessions are away always,
  so with unattended runs counted every line ten minutes after their
  last was told wherever a job's report had run between.
- Their line is a user message pi reads whose words are their own:
  typed at the window, sent by a client, or said from the launcher,
  which count from when they were written, though never from
  before the line read ahead of them, and only when the run they were
  sent to reads them. Words under the harness's header, as a reopen's
  or a spawn's brief, or in a peer's frame are not; neither is the
  sentence written for a bare Resume from the launcher, which is
  their act and no word of theirs, nor a line pi never reads. On a
  cloud room the words pi's command line gave it are not either: a
  seat's starter types that line there, never the person. pi reads
  each once, so the same words read again are a line typed, and a
  session started again in that pi, as a reload starts one, does not
  take them from its log for a line of theirs. A pi started anew
  does, as does a room's session under a host, whose first words
  come on no command line. When
  they last spoke is read from the session's log as it starts, a
  rollover carries it into a fresh log that may keep no line of
  theirs, and a move in its tree leaves it alone.
- A session that merged a change and let that turn and one more end
  with the Landed line neither naming the change nor said since is
  told once which change and when, read by its next request, or by
  its next run where the run ended there. The note asks where the
  change is, merged and still to reach the person's machine or live
  on it, since they read Landed as something to use now, and names
  a Waiting on line said before the landing. A ticked plan item,
  which lands too, is never told.
- A call that says what landed and nothing of a Waiting on line set
  earlier is answered with that line and its time, to clear, or to
  leave where it still holds: what was waited on most often came
  with the landing, and nothing else ends the line. The tool never
  clears it, since a session lands one thing while it waits on
  another.
- A Now line the session's own work has passed says so on the strip,
  before its words: "31 turns ago: ...". Work has passed it once
  thirty turns have ended since it was said and those turns worked
  twenty minutes between them: both, since a burst of quick turns on
  one task leaves the line true, and so does time the session sat. A
  turn's work runs from the later of the turn before it and the start
  of its run, five minutes at most, so a wait between runs adds none.
  The session is told once, in the run under way, or beside its next
  run where the thirtieth turn ended one: if the line still holds, say
  it again so its time moves, and if not, say what it does now. Saying
  the Now line clears the count. Said again in the same words after a
  telling, the next telling takes twice the work, up to eight times,
  so a session long on one task is asked less and less. A session with
  no Now line, or one that cleared it, is counted nothing: it claims
  nothing for work to pass, and the note behind a person's line
  already asks such a session for its standing. The count lives with
  the running session and starts again when it does or when it moves
  in its tree, since a log that rolled over keeps too few answers to
  count from. The note goes to a session with no terminal too, as the
  Landed note does: its standing is kept for whoever opens it next.
- A run's end is held to the strip (`ended.ts`). On 5 December three
  windows were each asked "where are we at?" with a strip 3 to 81
  minutes old, one with none, and each wrote a fresh one within 40 s
  of the ask: the strip was written once he had to ask. So a run that
  worked five turns over five minutes, or merged a change, and never
  said its Now line is sent back once to set it: by a job whose result
  starts the next turn, as away mode sends a run back, or beside the
  next run where no job host is loaded. It is judged once it settles,
  as away mode judges one, so a run that ends and goes on (a retry, a
  queued follow-up) is one run, and only where somebody reads the
  session. The run that reads the note is never sent back itself, so
  a strip left as it was costs one turn a run; and a Now line said
  again as it was after a send-back makes the next take twice the
  work, up to eight times, as the note of work past it does. A run the
  person stopped, or one that failed, is not sent back. A send-back
  still waiting to go out is taken back once the Now line is said and
  as the session shuts down, and no second waits beside it. The note
  asks for the strip and leaves the rest of the run be, since a run
  something else started may read it: away mode's own send-back, or a
  line the person queued. Not yet held off: a move waiting for the
  session, which a run holds up as away mode's send-backs no longer
  do.
- Each line the person says is written, as it is read, to one record
  (`lib/internal/session/own-lines.ts`): a file a day and machine in
  the realm's state folder `own-lines`, named
  `<date>-from-<machine>.jsonl`, each line a JSON object with `at`,
  `session`, `address`, `quest` (the one loaded then, or `null`),
  `machine`, `how` and `words`. A line was kept only in the log of
  the session it was said to, so an account of what the person asked
  for, and where, was rebuilt from thousands of logs by hand and came
  late. It is written here because this is where a line is told from
  the harness's own words, a peer's frame and a bare Resume, none of
  which is kept.
  - The date is the person's where the session's start names their
    zone, as a cloud room's does, and the machine's otherwise. The
    machine's name is read once a session.
  - `how` says how the line came, since not every word read as the
    person's is theirs. `typed`: at the window, or a client's plain
    line. `outside`: from the launcher, kept in the frame the harness
    puts round it. `look`: an answer picked from the look list, kept
    in the harness's sentence, whose title and ask are the session's
    own words. `skill`: a skill asked for by name, kept as
    `/skill:NAME` and what followed it, not as the skill's text.
    `start`: handed to pi on its command line, as a room's brief and
    a script's prompt are, which nobody at the machine typed.
  - Not kept: an answer picked in an ask, which goes back as the
    tool's answer; a talk held while the session is paused; an image
    said with a line; the typed form of a prompt template, which is
    kept as pi expanded it. A line pi reads twice is written twice.
  - It is an account to read, never a yes or a grant, and no proof of
    who wrote a line: any process of the account that can write the
    folder can add one, as it can to a session's log.
  - The folder is kept from other accounts (0700, its files 0600,
    narrowed where they stood wider), and a line is written through
    no link, to no file with a second name and to nothing that is no
    plain file, never waiting on a pipe. It is not hidden from a
    command run inside the fence on Linux, which can read it as it
    can a session's log, since the sessions that account for the
    person's asks run fenced and must read it. It is a second copy of
    any secret typed; nothing prunes it yet, and removing a session's
    log leaves its lines here.
  - A line that can't be written is dropped without failing the
    prompt, and the window is told once a session, with the reason.
    Nothing sends the record anywhere, so a machine's lines stay on
    it.
- A session asks how many lines the person said between two times,
  to which sessions and when, with the tool `person_said`, loaded on
  demand (`person-said.ts`). It answers from this machine's record
  with a count and never a line's words
  (`lib/internal/session/own-lines-count.ts`): a session that keeps
  a note for the person, or judges whether work was seen, needs to
  know whether they typed and where, and until 11 December only a
  session that could open the record, which holds every word, could
  say.
  - It counts a line only where its session, hypha and machine read
    as ids, and names a file it passed over by its day alone, since
    the folder is the account's and anything laid there by another
    hand would otherwise go out through a count.
  - A line handed to pi as it started is counted apart, since nobody
    at the machine typed it.
  - It reads this machine's record alone and says so. A line said at
    another machine is in that machine's record, which nothing sends
    here yet.
- The daily measure counts, from the same record, the lines of the
  last day that ask a cell what it is for, what it is called or
  whether it still has a purpose
  (`lib/internal/session/own-lines-asked.ts`), beside how many live
  cells state a purpose that reads cold (`scripts/purpose-count.ts`).
  Joel asked a cell that about thirty times in December, and each is
  a cell's record failing to say it.
  - A line is found by fixed shapes nobody checks against every
    line, so one that reminds a cell of its mission counts and a
    question put in other words is missed. It gives back a count and
    no word of any line.
- It counts from that record, too, the lines of the last whole day
  that ask a cell where it stands or what holds it, beside those
  that ask what it is for, each line one kind and each cell asked
  by its address (`lib/internal/session/own-lines-asking.ts`,
  `scripts/asks-of-cells.ts`). Joel on 17 December, to one cell:
  «what is stalling you». The strip and the launcher's rows are held
  to that count, and its aim is a day of none.
  - Each machine counts the lines its own sessions read and writes
    the day as numbers where a run from another machine may read
    them, so the realm's day is the machines' rows added with no
    line leaving the machine it was typed on.
- A fleet's subagent is never given the tool, since nobody watches its
  screen and its standing is its parent's to say; it is told none of
  the notes, is never sent back and has no line kept.

## Not Yet

Whether a run went unattended is known only for runs since the session
last started, so after a reload only the hour counts. Words from the
launcher count from when they were written only until a reload, after
which the log's time for them, when they were read, is what is known.
A merge the session was never told of is forgotten at a reload too,
though `lib/mesh/landing-history.ts` keeps it. Neither note is said to
a person who asks nothing: a window they only look at still has only
the strip. On a cloud room nothing says whether the person saw a run,
so a line within the hour has no note however long the session worked
alone. A log rolled before this was built carried nothing, and a host
that opens a compacted log holds it under a record of its own, which
carries nothing of this either: in both the person is taken to have
spoken when that record was made, which reads short, so a line within
the hour of a roll or a host's open has no note. The ask a session is
sent as its hypha ends is told apart here by how it opens; job-workflow
still takes it for a line of theirs.
No case drives either note through pi itself on the paths answer-first
never used (a prompt, a follow-up, launcher words), and a revert once
sessions hold `standing-owed` entries costs each of them one rewrite
of its provider cache from its first noted line: to switch the note
off, stop recording and leave the placing.

Whether what a session does has changed is not read: the count says
only that work went by, so a session thirty turns into the one task
is told too, and says its line again. On 4 December the window Joel
asked "where are we at?" for the twenty-eighth time had set its strip
seventeen minutes before (85PKB2's read of its log), so a strip that
is current still doesn't always answer him; what he was looking for
there is not known. A turn that failed or was stopped counts as one of
work, and a note queued at the thirtieth turn can be read just after
the session said a new line, which is why it ends "nothing to do if
you have said it since". No real session has drawn the mark yet.

A run that ends on questions to the person when evidence at hand
decides them (Joel, 4 December, 14:07: "i need for you to figure this
shit out") can be seen as it ends, since a run's messages come with
`agent_end`, and could be sent back once as an unattended run is. It is
not built here: how often a reply ending on two questions is one only
he can answer is to be counted from the session logs first.

The count is on the session's own strip only: the presence the
launcher draws carries the session's words without it. It counts
changes proposed through the review tools on this machine, so one
put up by hand, or by a session on another machine, is not in it.

Whether a background host's screen draws it as a terminal does is to
be tested; the dock mounts only where pi draws to a terminal.

The reading is said at a landing only. The same counts said after a
quiet stretch wait on the question a node asks an idle session having
a mark the harness can key on. A landing is counted from the record
of the hypha's own changes, which may not hold a merge yet at the call
that says it.

A landing is said as reached only against the machines the person
works at, which are the ones whose node says what they are built
from: once the build furthest behind holds the merge. Where no node
answers within three tenths of the reading's two seconds, where no
machine says its build, or where the host has given no answer yet of
one machine's build on the landing's trunk, it reads "not known as
reached", never "not reached". A machine built from a commit the
landing's repository doesn't hold can't be placed on that trunk: it
is left out of the deciding, and the landings' line names it, as
"Reach is read on kestrel; not known on tern.", so "reached" is
never read as true of a machine that was left out. At most three
machines are named a side, each held to a machine's shape and 32
letters; the rest are counted. A change merged and not on a machine
whose point could be read is also one of the open things, counted by
the seal's own function from the points kept here, so the count can
trail the seal, which asks the host, by one reading.

The block holds to 800 letters, its header counted, cut from the
bottom past that: the waits, then askers' addresses and machines'
names to their counts. That bound is not raised again by adding: the
next sentence wanted in the block takes the place of one that is
there, or goes in a tool's answer of its own.

The point a build holds is asked of the change's host
after the reading, without the call waiting, and kept, so the first
reading on a machine that keeps none says not known and the next one
says what was found. A merge that a later merge undid still reads as
reached, and a machine's system holding a merge is not every session
on it running it.

Four roads have a case of the library's and no live session yet: a pi
host's held log, a client's words over RPC, the compaction of a tool
answer that holds it, and a Mac.
