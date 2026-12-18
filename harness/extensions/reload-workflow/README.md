# Reload Workflow

Lets the agent reload its own session, onto the worktree it is
changing when it wants to, and carry on once the reload lands.

## Why It Exists

Trying a change to the harness used to mean merging it, waiting for a
person to reload, hearing back, and going round again. The session
logs hold about 330 "reloaded" turns. Gates fired before the person
could reload, the agent did not know a reload had happened, and a
change nobody had merged could not be tried at all, since a reload
loads the install and the install is `main`.

## What It Does

- **The `reload` tool.** The agent asks for a reload with a reason
  and, optionally, what to load: a checkout of this package, or
  `installed`. Left out, the session reloads whatever it runs now, so
  a tree being edited stays a tree; where pi's settings name no
  install and what runs is a store copy this account can't change,
  as on a room, whose pi is started with `-e` on a store path, it
  loads again what it was started with. `/harness reload` goes by
  the same rule.
  - A tree is loaded first in a pi of its own (see
    [Load Check](#load-check)), and a tree that does not load is
    refused with what failed, before anything is touched.
  - In a session whose commands run in the fence, the tool reloads
    only onto `installed`: a reload runs the code it loads outside
    the fence, and a tree is a folder the fenced commands may have
    written. To try a tree there, run it as a fenced command
    (`pi -p --no-session --no-extensions -e <tree> "<what to try>"`,
    which loads the tree alone, as the load check does).
  - Where pi's settings name no package at all, as on a cloud
    machine, whose pi is started with `-e` on a store path, there is
    no install to swap a tree for, and a reload onto a tree is
    refused. The tool's rule there says so before it is called,
    with what does try a tree: the same command, in a pi of its
    own, `<tree>` being the worktree's harness folder. It asks
    only whether the settings list any package, which needs no
    package manager to answer as the extension loads, so settings
    that list others and not this one keep the usual rule. On
    16 December five sessions on one such machine were told to
    reload onto their tree and each was refused (`rules.ts`).
  - On a room whose launcher says it takes a harness tree on a
    start (`takes-harness-tree` in the file it lays), a reload onto
    a tree is answered by a start: the seat asks its node, as the
    run that called ends, to start it again with
    `--harness-tree` and the tree's harness folder named last, by
    the checks and steps a start for a harness laid goes by
    (`room.ts`, `tree-start.ts`). The launcher takes the pair out
    and starts pi on the tree; nothing is kept between starts, so
    one made for any other reason, a park and a wake included,
    runs the harness laid again, and a session last told it runs a
    tree is then told, quietly, that it no longer does.
    - Before it is queued the tree must hold what the launcher
      needs of a harness and load in a pi of its own; a seat kept
      for good (no conversation kept across a start, a record its
      start wouldn't find) is told so as it calls.
    - It is the session's order, so it waits out nobody at its
      window. It is tried once: where something keeps the seat (a
      command out that a start can't carry, text typed and unsent,
      a node that refuses), the session is told why as a turn,
      since it ended its run to be started again. A run its person
      stopped drops it.
    - Neither away mode nor a job's result begins a run under it.
      From the end of the run that asked until its node has answered, the
      seat says in the reload's slot that a start waits
      (`lib/internal/reload/start-asked.ts`): away mode writes its
      send-back into the log and starts no job, and the pi the
      start makes sends it on (away-workflow's `held-back.ts`). A
      job's result that would start a turn stays unsent over the
      same stretch, and one whose end is not yet said keeps no such
      start: the quit writes it in the log and the start says it,
      as for a result a start for a harness laid goes ahead of. So
      a send-back's job from before the ask is no hold either, and
      away mode takes it back as the pi ends. A session whose
      person was away had each such start refused for a run under
      way and a job out (3Y8S66, counted 18 December 2026). Where
      the seat stays, the result and the send-back go as they
      would have. Not held: a command out still keeps the seat, as
      for any start on a room, and a message from a peer that
      lands in that stretch still begins a run.
    - The pi the start makes says, as a turn, that it runs the
      tree, or that its launcher did not take it and why, by the
      two variables the launcher sets (`PI_ROOM_HARNESS_TREE`,
      `PI_ROOM_HARNESS_TREE_REFUSED`) and, where it set neither,
      by the folder it loaded from. A launcher that refuses a tree
      starts the harness laid, so the conversation is kept.
    - `installed`, called by a pi its launcher started on a tree,
      starts it again with no tree named.
    - The harness's guards inside pi are the tree's from that
      start until the next: what a tree may be is the launcher's
      to judge, outside pi, and this side adds only the two checks
      above. A session whose commands run in pi's own fence is
      refused before any of this, as above.
    - Not held: a node from before a start could name a tree
      refuses the command, and the session is told so with the
      command that tries the tree in a pi of its own. Not proved
      by a test: a real launcher taking the pair; the tests stand
      in for the node and the quit, and no room's launcher says
      the word yet.
  - The reload waits for the run to end, then runs. When it lands, a
    turn says what was asked, which code now runs, from where and at
    which commit, and the agent carries on. Away mode keeps going
    through it.
- **A reload says first that it goes, and how the session comes
  back.** A reload ends the runtime that asked for it before the
  next is loaded, and pi draws a load that failed in the window
  alone, its reload returning as if it had gone: the runtime that
  asked has no log and no screen left, and with nothing written
  ahead such a reload leaves no entry, no file and no word to its
  model.
  Before pi's reload is called, on each road a session nothing
  holds takes (the tool, `/harness reload`, its follower's own, a
  host's reload of one conversation), the session now writes a
  `reload-going` entry in its log and a record of its own,
  `going/<session>.jsonl` in this extension's state folder
  (`says-first.ts`, `lib/internal/reload/way-back.ts`): that it
  reloads, who asked and why, the folder its code was loaded from,
  what it loads, how it comes back as the same session, and the way
  to bring it back by hand (pi's own `/reload` in its window, else
  `pi --session <id>` in its folder; in a host, `/harness reload`
  again). A reload somebody asked for draws in its window that it
  goes, how it comes back and that a start after one that did not
  land says what was tried, and no command to type: the way by
  hand is the session's, in its log and its record. One the
  session began itself draws nothing new, as its landing draws
  nothing.
  - Each step is added to the record as it is taken, by the file
    system alone, which a stale runtime can still use: pi's
    settings pointed at the tree, pi's reload called, pi's reload
    returned, the settings put back, and then that it landed, or
    that no runtime of this harness started, with what pi's reload
    threw where it threw. The record is kept until the session's
    next reload replaces it.
  - The next runtime to start on the session, by pi's own
    `/reload` or in a new pi, that finds the record neither landed
    nor said tells its session once, shown and starting no turn
    (`reload-not-landed`): when the reload began, from what onto
    what, each step with its time, the step nothing was written
    after, what runs now and where the record is. It is said once
    git has answered what this start runs, which it names. The
    runtime a reload is itself starting says nothing of it.
  - A failure the runtime that asked could still say, as a host's
    refusal or settings that would not point at a tree, ends its
    record said, so no later start says it a second time. A reload
    its host left for a carry or a move was not tried: its record
    ends on that, and no start says it.
  - Not held: a room's seat, which its node starts again and whose
    start the node and `reload-came-up` speak for; a rollover and
    an ask to begin again, which end no process of a session
    nothing holds; and a host's own restart, which its host says.
    Known wrongs: a session whose reload failed in place says
    nothing until something starts a runtime on it, since nothing
    of its own is left to speak; no test loads a real pi whose
    reload fails; a reload pi's own `/reload` made writes no
    record; and nothing removes the record of a session that has
    ended.
- **Every reload says what loaded.** pi's own `/reload` leaves the
  model a hidden note saying which code now runs, so the agent knows
  the code changed under it. Nothing is shown to the person, who did
  the reload.
- **Following the install.** A session that runs the install of a
  package its settings name reloads itself when that install's HEAD
  moves, so nobody has to mail every session to reload.
  - It waits for a moment that loses nothing: an idle session at
    its place in a ten-minute spread, a busy one when its run ends,
    and either only once
    `pnpm install` has followed a move that changed the lockfile.
    A pi-packages version is built whole in a folder of its own
    before its `current` link moves, so a root that is a link is
    ready as soon as its own install is newer than its lockfile; on
    29 October sessions had waited five minutes for an install
    that had already finished.
    An idle session's place is a share of the spread its session id
    fixes: on 6 November at 05:30 the 77 sessions that heard a move
    reloaded within about 2 minutes, idle ones too, and load average
    reached 127. A run ending reloads at once, since runs end at
    their own times.
    One session on the machine reloads at a time
    (`lib/internal/reload/turn.ts`): on 7 December 26 sessions on
    one machine reloaded inside four minutes of a release, 9 of them
    in one minute, while the person at its keys was being slowed. A
    session whose turn has not come keeps the code it runs, and asks
    again within ten seconds once idle and at its next run's end.
    The turn is free again once the runtime its holder's reload
    started has run ten seconds, once its holder's process has gone
    (a start through its holder keeps it into the new process),
    or two minutes after it was taken. A reload somebody asked for
    takes no turn.
    A turn lapses whether or not its holder's reload landed, so a
    version that loads in no session was taken by each in its turn,
    two minutes apart. So one session takes a version first
    (`lib/internal/reload/first-back.ts`, `waits.ts`): the first to
    call pi's reload onto what the install has now says so in a file
    the machine's sessions share, and says again once its new
    runtime has started or its reload has failed. A session that
    finds another went first and has not come back waits, asking
    again at each look, two minutes at most from when that one went.
    Past that, or where the first said it failed, it keeps the code
    it runs until the first comes back late, by any reload of its
    own that lands, or its install has another version, and says
    why once in a `reload-waiting` entry naming the first; its
    presence says `cannot`. The follower reads the version where
    the first writes it, as the session's live runtime names it. A
    hosted conversation goes by the same file; one its host left
    for a carry or a move takes its go back, since nothing was
    tried, and the next to ask goes first. Not held: a reload
    somebody asked for, which is theirs to judge. Known wrongs:
    nothing bounds the stay, so a first whose window was closed as
    it reloaded, or whose failure was its own, keeps the machine's
    other sessions on their code until the next version; a session
    that comes up on the version
    some other way, as a pi started on it, lifts nothing; and a
    hosted conversation says it goes first as it asks its host,
    which then waits out a run begun meanwhile, so the rest may
    read it as not come back until it has.
    Background work is no reason to wait: it keeps running
    through a reload, and their results arrive in the reloaded
    session (see [job-workflow](../job-workflow/#through-a-reload)).
  - A session at rest that has made no run since it last reloaded
    leaves what its install has now until that has been laid an
    hour (`lib/internal/reload/rest.ts`, `REST_MS`). Every lay
    reloaded every idle session: on 16 December a machine with a
    dozen idle sessions took three lays in an hour, and in the four
    minutes after one of them five idle sessions each cost 5.9 to
    10.9% of a core, against 4.75 for one that did not reload. Code
    a session doesn't run can wait, since nothing in it is used
    until the session next makes a run. So an idle session reloads
    at most once an hour however many lays land, and one that works
    takes each lay as its run ends, as before.
    The hour is counted from the first lay it lacks, so later lays
    don't move it: its installer's own mark of leaving the version
    the session runs (`retired/`), else the time of the install's
    link, and never later than when this runtime heard of the move.
    Where that reads as older than the session's last reload, as
    for a reload that took no lay, it is counted from the reload,
    so no reading has an idle session reload twice in the hour. At
    the hour it still waits its place in the spread. When it last
    began a run and when it last reloaded in place are kept with
    the session, since a host's conversations share the code they
    loaded; on plain pi they are the process's, so a new session
    begun in it counts the last one's run. One that never reloaded
    in place counts from when its code was loaded. So a pi that starts has nothing to forget: it
    begins on what is laid, with no run made. It says
    why once, in a `reload-waiting` entry naming the time, and its
    presence says `waiting`. Not held: a run's end, a carry's ask
    to reload now, a reload somebody asked for, and a start over
    extension links that moved, with a lay or without. Known wrong: a session that is at
    rest because it waits on a peer's word runs the older code for
    up to the hour and its place after the lay, though the word,
    when it comes, is read by that code; the run it starts ends in
    the reload.
  - An ordered carry can't wait out the spread, and a session that
    goes on code its install left long ago may lack the fix for what
    its carry meets. So a carry whose first look finds the session
    more than a quarter hour behind its install says so as it asks
    the follower to reload the session now (`follow-now.ts`): it
    takes the machine's turn as ever, leaves the order for the
    runtime the reload starts, and that runtime carries. Where it
    can't reload (a move waits, another session has the turn, its
    host failed the last try) it says why, and the carry is
    refused. Inside that bar the ask says nothing of it, the
    follower reloads nothing, and the carry goes on the code the
    session runs; a reload already on its way takes the order all
    the same. Where the carry can't read how far behind the
    session is (the version it runs is gone, or its install kept
    no record of leaving it and its link moved within that bar),
    the ask says that, the follower reloads the session if it
    found the install moved, and one that isn't reloaded carries
    on the code it runs, refused for nothing, with why kept in
    its journal. A runtime that ends takes its answer back, and
    the next one's follower leaves its own. A room's seat answers
    the same ask by its own follower's reading of that bar, since
    a store folder has no installer's record for the carry to read
    (`room-now.ts`, below).
  - It does not wait for the cache: pi sends tool and section
    changes without rewriting it, now that no hook forces the system
    prompt (agentic-harness.pi#641).
  - Every reload, whoever asked, waits until the session has been
    idle for a second with nothing queued, since a run a compaction
    cut short is resumed just after it ends.
  - In a busy session the harness's own deliveries filled every
    such second: on 29 October a reload waited 35 minutes while
    background results and mesh notes started each next run. So
    while a reload waits, a background result waits up to ten
    seconds after a run ends, and a mesh note is said without the
    turn it would start, which the landing starts instead, or mesh
    itself ten seconds on (`lib/internal/reload/hold.ts`). A
    compaction's resume is never held so.
  - A reload the session's install asks of it goes only on the
    session's turn in the machine's line, and until that turn comes
    nothing is asked for. Both are held then too, for up to thirty
    seconds, and the session asks for its turn again every few
    seconds without waiting its place in the spread, since its run
    had ended; every second while a note's turn is put off, so the
    hold pays at the next turn given back. Not over a link moved
    onto other code, which no reload can follow, and not in a host;
    over a link made again onto the same code it is held as over
    none. Every note put off shares one clock, which a run begun
    some other way ends: that run reads them. Only a note that
    finds pi at rest is put off, and one put off as a compaction
    runs is started once pi rests.
  - With a turn put off, the session asks its holder for no start
    again, which would lose that turn: over links made again onto
    the same code it reloads, and over links moved onto other code
    the note starts its turn first and the look after that run
    asks for the start.
  - A session nobody is at has no such second at all: each run ends
    in a compaction, which resumes it as it lands. So a reload
    already waiting there takes the still moment the compaction
    says (`session:still-moment:v1`, see
    [compaction-workflow](../compaction-workflow/)): the run is not
    resumed, the second passes, and the runtime the reload starts
    resumes it from the log. A reload that then loads nothing, called
    off by a carry or thrown, gives the moment back
    (`session:still-returned:v1`) and the run resumes where it is.
    Only a reload whose command is already waiting takes one, and
    its log says so (`reload-took-still`); a hosted conversation,
    which its host reloads, listens for none. A reload the person
    typed is not called off by the run's stop: its command waits for
    that stillness.
  - Afterwards one line in the model's context, not shown, says it
    reloaded and everything that came in by then: a merged pull
    request by its number and title, anything else by its subject.
    The person sees which code runs in the status bar; shown, one
    notice per install filled idle sessions with eight in an hour.
    It starts a turn only when a delivery put its turn off for the
    reload.
  - A session running a tree is never moved, and only a session
    somebody sits at follows: not a subagent, nor a print-mode run.
    `PI_FOLLOW_INSTALL=off` turns it off.
  - One `fs.watch` per install's git directory, read once the
    checkout has been still for three seconds. An install named by a
    link is also read every 30 seconds and at every settle: a watch
    can be lost without a word, and on 29 October nine sessions stayed
    five installs behind for five hours. A version removed from
    under its session is read as a move too, while the link leads
    on: it is known by where it sat in the install.
  - Its own reload, handed to the command and waiting ten minutes with
    none under way, is asked again. The first time, a `reload-held`
    entry in the session's log says what held it.
  - A session that heard its install move but holds back says why
    once, in a `reload-waiting` entry: it runs another install, another
    reload is waiting, or its context has gone. An install the start
    couldn't read, as when thirty sessions start at once, is read
    again rather than taken for a tree: on 30 October three idle
    sessions stayed six hours on the code the restore loaded.
  - What it runs and whether it follows is said for its presence too
    (`lib/internal/session/code.ts`): `following` as it starts,
    `waiting` once a move is heard and with each reason as it comes to
    hold, and `cannot` where its extension links moved and nothing
    starts it again. Where several reasons hold in one look it says
    the last alone, so the time a reason has stood stays true. One
    that runs a tree says `waiting` from its start, and a hosted one
    whose host failed its reload says that. `cannot` is also said of
    a refusal that passes by itself, as its person being at its
    window: the reason says which. A session that follows nothing
    says its version alone, and so does a room's seat, whose room
    follows for it and tells nothing yet. Every saying carries when
    the code was loaded, which a rollover or a resume leaves and a
    reload moves, so a reload is timed by that and never by when a
    reason came to hold. On 7 December eleven
    sessions could not take a release, and which they were was read
    out of the end of each one's log.
- **A room's seat follows the harness its node lays.** On a room, a
  worker machine, pi's settings name no package: the launcher reads
  the node's harness link once, as a session starts, and hands pi that
  folder. So nothing above ever moved a sitting seat, and on
  5 December one seat of 94 ran the harness its node had laid; the
  rest ran the one they had started on. A seat now reads that link
  every 30 seconds and at every settle (`room.ts`). When it leads to
  another harness, one its launcher would start a session on, the seat
  asks its node on the worker socket to start its hold again on
  `pi --session <its id>` with its model flags, each named once
  (mycelium's `AgainOwn`), and quits with the code that says it
  parked, so its hold starts that command at once, on the laid
  harness.
  - What its launcher says, each of the four words named below, is
    read as the session judges, from the file its machine lays at
    `/etc/pi-launcher/says` (`lib/internal/reload/launcher-says.ts`):
    a word alone on a line, `keeps-sessions`, `begins-carried`,
    `begins-where-held` or `cut-takes-moved`, with empty lines and
    lines opening `#` skipped. So a launcher laid under a running
    session is followed at its next look, with no start between.
    Where the file stands it alone is read, and a word it lacks is
    taken back whatever the session began with. Where none is laid
    the variables below are read, as the session began with them.
    Something laid there that can't be read says nothing, and the
    session's log says so once for a harness laid.
  - It asks only where its launcher set `PI_ROOM_KEEPS_SESSIONS=1`,
    which says it keeps a session's conversation across a start. A
    launcher that didn't say so as the session began may start it on an
    empty conversation, so there it keeps the code it runs and says
    that its machine's launcher did not say it, once, in a
    `reload-waiting` entry.
  - It asks only where its record lies directly in pi's sessions
    folder, which is the one folder a room's start made again reads.
    A session a carry brought lies in a folder of its own beneath,
    so that start would find no conversation and nothing would come
    back: such a seat keeps the code it runs, and its entry says
    where its record lies and which folder a start reads. Where
    neither can be told it keeps its code too.
  - It asks only where the folder it runs in still stands, since
    its node starts it again there. A seat whose work is done may
    sit on with that folder removed under it; on 9 December one
    asked, was told yes and quit, and nothing came back. Such a seat
    keeps the code it runs, as does one whose folder can't be told,
    and its entry names the folder. It looks before it asks and
    again last of all before it quits, taking back what it named.
    A folder made again at the same path is not the one it began
    in: where the kernel names the folder its pi sits in removed,
    the seat stays whatever stands there, since a holder keeps the
    folder it began in and whether a room's hold enters the path
    afresh is not read from here. That seat stays until its hold is
    ended and begun again, which only whoever keeps the room can do;
    its one entry is all that says so. Not read: the hold's own
    folder where a carry brought the seat and its launcher entered
    another, which the seat can't see from inside.
  - A seat a sprout started asks only where the tree it runs in
    still stands on the branch of its sprout's name
    (`lib/internal/reload/sprout-tree.ts`). Its room cuts that tree
    again before every start and refuses one that stands elsewhere,
    so the start would begin outside it, at pi's own question, which
    nobody answers. The seat reads the tree nearest beneath the
    folder named for its sprout; where that tree can't be opened or
    what it stands on can't be read, it stays too. It looks before
    it asks and again before it quits, and asks once the tree is
    back on its branch. A room whose cut takes a tree on any branch
    sets `PI_ROOM_CUT_TAKES_MOVED=1`; there the seat stays only
    where the tree no longer holds the branch of its sprout's name,
    which that cut refuses still. Not seen: a start that brought a
    name of its own, whose folder no shape tells from any other.
  - A seat asks only where something says a start made again would
    begin in the folder its conversation was made in
    (`lib/internal/reload/begins-held.ts`). A room begins such a
    start where its cut names, else where its hold was started when
    that is a tree's folder, else in the worker's home; pi keeps a
    conversation under the folder it was made in, so begun elsewhere
    it asks, before any extension loads, whether to fork it, and
    nobody is at that terminal. On 11 December a seat started again
    so sat there deaf and nothing said so. A seat can't see its hold
    from inside its fence, so it goes by three things: its room set
    `PI_ROOM_BEGINS_WHERE_HELD=1`, which says such a start begins
    where the conversation was made or ends without starting pi; a
    carry brought it, and its launcher asks where it begins (below);
    or it runs in the tree cut under its sprout's name, where that
    cut begins it. A fourth is asked of its node as the seat starts
    (`HeldOwn`, `lib/internal/reload/laid.ts`): the folder its hold
    was begun in, which vouches where it is the folder its record's
    first line names and the folder the seat runs in, since a start
    under any launcher then begins there or in a tree cut at that
    path. PUR3W9 read 91 holds on eleven machines on 16 December:
    every one of the twelve starts made again with hold and record
    in one folder ran in it, under four launchers. Any other seat
    keeps the code it runs: a hold
    begun in the folder all trees lie in, a sprout begun under the
    worker's home and a cut that made no tree all come back in the
    worker's home. Its entry says why, and its session is told why
    and that nothing it does ends the stay: the word is read as a
    seat starts, so it follows once whoever keeps its room starts it
    again under a launcher that says the word. So lay a harness
    holding this on a room only once its launcher says the word, or
    its sound seats stay too. The last look before the quit judges
    this again, since a tree may go while the node is asked. Not
    held: a seat that parks, whose wake begins the same way.
  - A seat a carry brought asks all the same where its launcher set
    `PI_ROOM_BEGINS_CARRIED=1`, which says a start made again begins
    in the folder the seat arrived in: the launcher asks
    `pi-carry begins --session <its id>` which folder the record
    runs in, enters it and names the folder pi keeps for it, as at
    the arrival. The seat puts that question first, to the program
    the launcher asks and by the same name
    (`lib/internal/reload/begins-asked.ts`), since on a room that
    name is the room's own harness and not the laid one this seat
    follows: an older one that knows no such question answers
    nothing, and the seat stays. It takes an answer by a launcher's
    rule, an exit of 0 and one line that is a whole path, and asks
    only where its own record is the one that answer leads to, and
    is the record of the id its start will name. A look keeps an
    answer five minutes; the seat asks afresh last of all before it
    quits, and where that misses it takes back what it named and
    stays.
  - What it is answered holds for that moment. The start is made by
    whatever launcher and program its room runs when it comes, so a
    room whose image changes in between, or a record laid beside
    its own after the last ask, is not seen. No test starts pi: the
    tests run the program and a stand-in for the launcher's asking,
    and a room's first such start is watched by hand.
  - It goes at a moment that loses nothing: with no run under way, no
    message waiting, no background job out that its quit can't
    carry, no prompt open, nothing
    typed, no reload waiting and no carry or move of its work under
    way. A wait for word goes with it: its quit writes it in its
    log and its start takes it up, reading its tray again a minute
    on, up to five times, where its node answers nothing at first
    (`lib/internal/session/restart-carries.ts`). A wait may stand
    for days, so one that held the start would keep a session on
    the code it runs for as long. A bash call still holds it, as a
    review round, a fleet and an end not yet said do, and it says
    which: a room's pi runs in a pid space of its own that ends
    with it, so a call there can't be known to outlive its quit.
    So does every job where the job workflow on its bus is from
    before it carried. A session that keeps a command out, laid
    again as each ends, was busy at every look, since each end
    started a turn at once: on 16 December 2026 such sessions ran
    harnesses many lays old. So the job workflow asks, before it
    says a result that would start a turn, whether the session
    starts again ahead of it (`startsAhead`, in the same file), and
    at the end of its last command out it does, by the same checks
    and whatever its place in the spread: the result stays unsent,
    the quit writes it in the log, and the start says it, once, so
    its turn runs on the harness laid. An end that finds another
    command out, its person at its window or its node unwilling is
    said as before, a second later at most. Known wrong: a command
    that never ends and two that overlap for good leave no such
    moment, so a session with either still keeps the code it runs;
    no pi was started again at a command's end on a real machine,
    nor with a wait out; a wait
    still holds a park, and the park watch's own start again; and
    a record that can't be written at the quit leaves a wait
    stopped and unsaid, where a bash call's end would be said.
    Unread: whether pi's shutdown can fail after the job workflow
    let the wait go, which would leave the seat up with no wait.
    And not under its person's eyes: a key, a click or focus
    arriving at its window holds it ten minutes, since a start blanks
    the window for half a minute (Joel, 13 December 2026, of one
    that went under a session he was shown). Known wrong: a window
    he only watches, touching nothing, goes after the ten minutes
    all the same, and a window joined again says nothing a seat
    reads. The hold is for the seat's own moment alone: an ordered
    carry's ask to start again first is their own order and passes
    it, the `reload` tool's answer leaves it out, since whether they
    are there as the run ends isn't known as it is asked, and a
    reload keeps when they were last there (the reload's slot). An
    idle seat waits its place in the ten-minute spread; one
    whose run just ended goes at once. A run that began while the node
    was asked keeps the seat, which asks again as that run ends.
  - What it named and didn't leave by, it asks its node to take back
    (`UnnameOwn`), so its hold starts nothing the seat no longer
    means: after a run that began while the node was asked, and after
    a quit that didn't hold. It asks that first of all, before it
    names anything, so a node that can't take a naming back is never
    given one. A take-back that fails is asked again before the next
    naming.
  - Its exit is armed as parked before the node is asked to name the
    command, not once the node says yes, and is taken back where the
    node refuses, the ask fails or a run began meanwhile. pi catches a
    TERM or a HUP and exits 0 by its own hand, and under a naming an
    exit of 0 would end the hold and its window, where the parked
    code starts the command named. Taking it back leaves standing an
    exit a park armed before or since (`parked-exit.ts`).
  - A node from before either ask is asked no more for the harness
    then laid, and asked again for the next, since a node is laid
    again too. Any other refusal is said in the node's words, and
    asked again ten minutes later.
  - A node paces a machine's seats under a harness it has just
    laid: the first to ask is started again, and the rest are
    refused until that one presents from a new program. Such a
    refusal carries a mark beside its sentence
    (`lib/internal/reload/lay-mark.ts`), and the seat goes by the
    mark and never by the sentence (`its-turn.ts`). Told to wait,
    it asks again a minute on, in no place of the spread, and keeps
    no job's result back meanwhile: a start made again presents in
    about half a minute, and ten minutes would bring every lay to
    all but one seat of a machine ten minutes late. Told the lay
    has stopped, since the first to go didn't come back, it asks no
    more for that harness until its node's link names another, at
    a look, a run's end, a job's result or an ask from outside,
    and its session is told once that it follows the next harness
    laid. A mark on a start that named a tree, a mark whose value
    isn't known, and no mark at all are held ten minutes as
    before; a node from before the mark says none, so nothing
    changes under one. Known wrong: a runtime a reload made has
    forgotten a lay stopped, and asks its node once more to hear
    it again.
  - A seat that stays writes why, each reason once for each harness
    laid, in a `reload-waiting` entry, and its own session is told:
    which is laid, which it runs, and what keeps it. On 11 December
    a seat that stayed through three lays had written of one, and
    seats asked to end their runs so they would follow could not
    have: their sprout's tree stood on a work branch, which their
    room's cut would not take. What a start would lose now (a
    message waiting, a job out, a prompt open, words typed, a
    reload, a carry or a move) passes by itself, and one such hold
    is told for a lay; a run under way alone is not, since its own
    end asks again. A stay no waiting ends is told each reason once
    for a lay, and is promised no start by itself. A seat kept by a
    moved tree is told the road that fits: stand the tree on the
    branch it was cut as, hold a branch of that name again, or
    move. A node's refusal is told as a refusal and its words stay
    in the log. The telling is handed to pi to start no turn, so it
    steers no run, and one this conversation already holds from an
    earlier runtime is not told again.
  - The `reload` tool, asked for the newest harness on a seat whose
    node laid another, reloads nothing and answers from the
    follower: that the seat starts again once the run has ended, or
    what keeps it. A reload there read the folder the seat already
    ran and said it had reloaded. The answer ends no work, since
    nothing starts a turn after a start made again: the session is
    told to carry on, and that `onto: "installed"` reads its
    folder's settings again now. Being asked writes nothing, and
    leaves out what the run itself ends (a message it has yet to
    read, a prompt it opened).
  - A seat's place among its room's seats is counted from when it
    heard of the harness now laid, so one that stayed through an
    earlier lay does not ask the moment the next is laid.
  - A seat at rest that has made no run since its pi began leaves
    the harness laid until it has been laid an hour, as a session
    following its install does (`lib/internal/reload/rest.ts`): a
    start made again costs more than a reload, and an idle seat
    took one at every lay. The hour is counted from the link's own
    time as the seat first saw it lead elsewhere, which a later lay
    leaves unless a look between found nothing laid elsewhere, and
    from when its pi's code was loaded where the link reads as
    older. At the hour it waits its place among its room's
    seats. It writes why once for a lay, in a `reload-waiting`
    entry naming the time, and its session is told nothing, since
    the rest passes by itself. Not held: a run's end, an ordered
    carry's ask and an ask from outside to begin again.
  - An ordered carry asks the seat to start again first
    (`room-now.ts`), and the seat does only past the quarter hour
    an install's session carries inside. Until 17 December 2026 it
    started again whatever it was told: an idle session 2.6
    minutes behind a lay spent 7 seconds of its move starting
    again on the machine it was leaving. The time is the follower's
    own record (`lib/internal/reload/lacked.ts`): the link's time
    at the first look that found another harness laid, after a
    look that found the seat on the one laid, which a later lay
    leaves, as does a look that finds no link or less than a
    harness laid. Inside the bar the seat stays, with nothing to say,
    and the carry goes on the code it runs, naming both harnesses
    in its done file. Past it the seat starts again by the checks
    any start passes, and the start takes the order up. A follower
    that never saw its seat on the harness laid has only the link's
    time, the latest the seat's code can have been left: past the
    bar by that it starts again, and inside it, or where the link
    says no time, its lag is unread and it starts again as before.
    A start already on its way is waited for all the same. A seat
    at rest between the quarter hour and its hour is past the bar,
    and starts again for its carry. Known wrongs: a follower made
    anew in the same pi, by a reload in place or a new
    conversation, forgets what the last one saw, so its seat
    starts again first though inside the bar; and a pi stopped
    through two lays reads the later one's time at its next look,
    so it may go as inside the bar though past it.
  - A `reload-restarting` entry names the harness it went for. A
    seat that finds itself started for the harness still laid, and
    not running it, stays as it is rather than start again each look.
    A seat whose quit didn't hold says so in a second entry, takes
    its parked exit, its bus ask and its node's naming back, and
    follows again ten minutes later.
  - The pi that comes up answers that entry with one of its own,
    `reload-came-up`, naming the harness asked for and the one it
    runs (`came-up.ts`, `lib/internal/reload/came-up.ts`): the pi
    that went can't say whether another came. It writes none where
    it began before the ask, as the pi that asked did, or where the
    entry is answered or says the session stayed.
    A start takes seconds: of 197 in one worker machine's logs on
    18 December 2026, 193 came up within eight, and the other four
    took from 145 seconds to ten minutes. That day a session that
    quit at 08:50 had no pi until 11:27, and its first turn opened
    on its command's result with two cells' questions under it, as
    if no time had passed. So a mark made two minutes or more after
    the ask keeps the milliseconds between (`downMs`), and the pi
    that writes it tells its session once, in a message that starts
    no turn (`lib/internal/reload/long-down.ts`): when it went,
    when this pi came up, how long between, the harness asked for
    and the one it runs, that what started it is not known to it,
    and that whatever peers sent meanwhile waited as long, to be
    said to each it answers. It is laid before the start waits on
    git, ahead of what other extensions hand the session as it
    comes up; into a turn already under way it is put as that turn
    runs. A start inside the two minutes is told nothing, and its
    mark is as it was; a log that asked for no start, as one moved
    or reopened, is told nothing either. Known wrongs: a start in
    place over links or a grown process (`start-over.ts`) names no
    harness, so it writes no mark and is told nothing however late;
    a pi that ends between its mark and the message leaves it
    unsaid; and nothing counts `downMs` yet.
    `scripts/restarts-came-up.ts` counts a machine's logs by the
    two, for each harness laid: starts begun, came up, and what
    became of the rest, with the starts asked onto a tree counted
    apart from any harness. Known wrongs: a harness from before the
    mark writes none, so starts onto it are said as not read; and
    a session that asks and then takes a turn in the same pi, as
    one did on 17 December 2026 in the instant a compaction
    resumed it, is counted as having gone on, and nothing here
    mends it.
  - It says the start on the bus (`session:restart-ask:v1`, already
    `restarting`) so the mesh keeps its talks for the start to carry
    on with, as for a restart in place, and says it as a park too
    (`session:parking:v1`, no wake file), so its presence says
    parked, not ended, while it is away, and a quit that didn't
    hold takes that back (`session:park-undone:v1`). Not proved:
    that a machine reading it over a link keeps the session listed
    across the gap; only a read of home across a seat's own start
    says so. The park watch leaves such an ask alone.
  - Only the seat itself, running a harness its node laid: not a
    hosted conversation, a subagent, a pi with no screen, a pi started
    from another pi's command, or one run from a tree, and
    `PI_FOLLOW_INSTALL=off` turns it off too.
- **A room's seat asked from outside to begin again.** Only a new
  process takes a launcher's new word or a setting read at a start,
  and until 16 December only a lay made one. That day 51 sessions on
  seven machines were each told to name their hold's next start,
  park it and end their pi from their own shell, round every check
  above; one came back in another folder than its conversation was
  made in and stood at pi's question 32 minutes, its two commands
  cut. So another cell asks with a steer whose act is `again`
  (`echo '{"act":"again","at":"<ISO time>","from":"<its address>"}'
  | mycelium steer <the session's address>`), which the mesh hands
  to the seat's follower (`asked-again.ts`,
  `lib/internal/reload/begin-again.ts`). The follower weighs it by
  the checks a lay is weighed by, the same code, and answers the
  asker by a mesh message each time where it stands.
  - Where a check that doesn't pass by itself refuses (a room that
    keeps no conversation, a record or a folder a start would miss,
    a tree that moved, a start nothing says begins where the
    conversation was made), it stays as it was and the ask is
    dropped, said as a finding with the check's own words and what
    would satisfy it (`kept-said.ts` `askedMends`).
  - Where something that passes holds it (a run, a fleet or a
    round out, a prompt, its person at its window), it says so
    once, naming it, and goes by itself at the first look or run's
    end that loses nothing. A run that gives way to something named
    is said once more. An ask stands a day, and through two quits
    that didn't hold; then it is dropped and said so.
  - It waits on no background command. On 17 December eighteen
    sessions were each asked to stop their timers and watchers by
    hand before such a start could go; nine then had no turn for
    forty minutes in which to lay them again. So just ahead of its
    quit the seat asks the job workflow to stop each command its
    session has out (`stopForStart`,
    `lib/internal/session/restart-carries.ts`), and writes each,
    with its command whole and when it was begun, in its
    `reload-restarting` entry beside who asked. The pi that start
    makes says them to its session once, as a turn
    (`stopped-said.ts`), for it to lay again what it still needs;
    a start that stopped nothing takes no turn. A seat whose quit
    then didn't hold tells its session at once. A harness laid
    stops nothing, and waits a command out as before.
  - As it quits it says that every check passed, the session and
    the folder it begins in, what it has out that the start takes
    up, and which commands it stopped. It goes whatever harness is
    laid, on the one its
    node's link leads to, and waits no place in a spread: whoever
    asks several seats paces them.
  - The start that follows tells the asker it is back, with the
    seconds since the process before wrote that it left. Each ask
    and answer is a `begin-again` entry in the session's log,
    stamped with the process that wrote it, which is how a runtime
    a reload made takes up what stands and how a start knows whom
    it owes word.
  - A parked session is not woken for one. Reading it as it next
    starts, it answers that it has begun again since, as does any
    session whose pi started after the ask was written.
  - The person's own ask (a steer naming them or nobody) is their
    order: it doesn't wait out their being at its window, and is
    answered in that window.
  - Not held: a session no follower runs in (off a room, hosted,
    with no screen, from another pi's command, with following off)
    answers that it stays, since nothing there can ask a node for a
    start. Not proved by a test: a real pi begun again by an ask;
    the tests stand in for its node and its quit. An asker on
    another machine reaches the session only where every node on
    the way knows the act; an older one refuses the steer.
- **MCP servers kept across a reload.** pi drops what an extension
  registered as it loaded, so on 30 October every reloaded session
  lost the tool gateway. The servers pi lists as a reload begins are
  registered again once it lands, where the reload lost them, and pi
  connects them at once. One the reload kept is left alone. In a
  host each conversation keeps its own, so another starting or
  reloading meanwhile neither clears nor takes them.
- **Work left for a replaced session never ends pi.** A reload,
  rollover or switch makes the old context throw pi's stale error on
  every read, and work still on its way that reads it rejects. When
  nothing watches it, Node raises an uncaught exception and pi exits:
  on 7 November one footer item ended sessions that way dozens of
  times. One handler per process drops exactly that rejection and
  writes it with its stack to `stale-rejections.jsonl` in this
  extension's state folder, so each is found and fixed where it
  happens. Any other rejection is thrown again, and pi crashes on it
  as before. In a host the process is the host's, so its entry
  installs the net once and no conversation's load adds it.
- **`⇄` on the footer** while the session runs code other than the
  install pi's settings name, muted, and only then.
- **`/harness`** says what runs, from where, at which commit, and
  where the install is. `/harness reload` reloads onto it again: pi's
  own `/reload` goes back to the install.

## How It Works

pi gives `reload()` only to a command's context, never to a tool's,
and reloading under a streaming run would pull its tools away. So the
tool only records the request. On `agent_settled` it is handed to
`/harness reload` through `pi.sendUserMessage` with
`expandPromptTemplates`, pi's own way to dispatch a command, which
runs it with a full command context once the settle is over.

pi tells packages apart by where they come from, so a tree added
beside the install would load as a second copy, every tool registered
twice. The command instead points the install's own entry in the
personal settings at the tree, reloads (pi re-reads its settings on a
reload), and puts the entry back in a `finally`, whether the new code
came up or not. Settings name the tree only for the seconds the
reload reads them, so other sessions, and this one's next `/reload`,
keep the install. Both writes go through pi's `SettingsManager`,
which locks the file and writes only the fields it changed.

What survives the reload is a slot on `globalThis` under a
`Symbol.for` key (`lib/internal/reload/slot.ts`). The old runtime
leaves its request there; the new one leaves the function that says
the reload landed; the old command calls it once `reload()` returns.
A runtime started any other way drops a request left there, so pi's
own `/reload` cannot set off a second one.

A reload and a rollover never overlap. pi's `reload()` loads for
seconds before it starts the new runtime, and on 2026-11-03 one begun
as a rollover switched finished on the log left behind: a live
runtime on the old log, its follower on older code, reloading the
live session every 30 seconds. The rollover now marks the slot
(`rolling`) while it switches and declines while a reload is asked
for or under way; the follower waits out the mark, and the command
does nothing under it, saying so. A session the process rolled away
from (`lib/internal/session/left.ts`) that starts again follows
nothing, since its start would stop the live session's follower.

A landing the agent asked for is said through the job host, the only
thing that starts a turn nobody typed. One the person asked for is a
hidden custom message.

A reload can't take a moved extension link. Node's resolver keeps the
real path of each link it resolved for the life of the process, and pi
hands its loader the link, so after a link in `~/.pi/agent/extensions`
moves, a reload reads the new entry file against the first target's
helpers, or fails once that target is collected: on 2026-11-11 the
work proxy's link moved and reloads failed with "Cannot find module
'./optimize-images.js'". So when the install moves and a link there
was made after the process started (`lib/internal/reload/extension-links.ts`),
the follower asks the park watch to start the session again on its own
log through its holder (`session:restart-ask:v1`), as a rollover does.
A link made again from one Nix store folder onto another the same, file
for file and byte for byte, with the first still there, is told apart:
the Mac's switch remakes its work links onto the pi config's new
store path whether their code changed or not, and on 2026-11-26 that
kept 25 of its 125 sessions, each with a command out, on code up to two
days old. An import reaching out of a link's folder isn't compared and
keeps resolving against the first target, so the session still starts
again where its holder can; where its holder refuses, it reloads rather
than wait, saying why once. That reload reads the links again after
waiting for the session to be still, and is taken back if one moved onto
other code meanwhile. Each process notes its links' first targets once,
and keeps each comparison it read whole; one whose read failed is read
again at the next look. A link made again onto the real path it first
led to is no move at all. A link to a single file, a folder outside the
store, or a link within the folder that resolves out of it always counts
as moved, and the follower's log names why each link counted.
The restart waits for the session to be idle, keeps its fence and spawner,
and opens or moves no window; a session its person may be looking at,
or one nothing holds, keeps the code it runs, says why once, and asks
again ten minutes later. A reload somebody asks for still reloads, and
warns that links moved onto other code load from their first targets;
one made again onto the same code isn't warned of. A runtime
that starts with such links came up through a reload, so it asks for
the same restart once idle, whether or not the install moved: that is
how the first swap after this change reaches pis whose follower
predates it.

A reload keeps the process, and with it much of what the code before
held. On 2026-12-17, in one folder on one harness over the same
minutes, a pi begun that day held about 400 MB and rested at 1.33% of
a core, while two whose processes had taken a week of lays held 782
and 987 MB and rested at 4.80 and 4.67%: each heap collection costs by
what the process holds. So at a lay, a plain pi whose process holds
more than 600 MB resident and has reloaded in place since it began
asks for the same restart where it would have reloaded once more
(`lib/internal/reload/grown.ts`, `start-over.ts`): the same
conversation, session id and window, in a new process. All that holds
the restart above holds this one. Refused, with no log to start on,
or with a turn put off for its reload, it reloads as before and says
why once in a `reload-waiting` entry; nothing is shown. The measure is
the process's own and no clock's: a restart in place keeps the pid and
the time the process began, so its age says nothing of its image. One
that never reloaded in place is left, however large, and what a
process holds at the first lay it takes is kept with it: it starts
again only once it holds 128 MB more, so a pi that is large from its
start doesn't start again at every second lay with nothing given
back. A process this first reaches by a reload has no such first lay,
and the bound alone decides it. A reload somebody asked for while the
follower read what came in is left to run.
The lay that brings this to a pi reloads it in place, since the code
before hands that one on. Not a hosted conversation, which its host
reloads in the host's own process and nothing starts again alone; and
a room's seat is started again by its node at every lay already.
Known wrong: the bound comes from that one read; a pi whose person
is at its window within ten minutes of every lay, or whose desktop
can't say which window is focused, reloads in place each time and
keeps what it holds.

Each process holds the pi install it started on from a switch's
collection (`lib/internal/install/held.ts`), so its subagents and
councils keep working. When it couldn't, the first session with a
screen says so once, as a warning. A session replaced before the hold
answers, or one with no screen, leaves the note for the next, so a
background host, whose conversations have no screen, never says it.
Any other failure to say it is kept as a JSON line in
`held-note-faults.jsonl` in the workflow's state folder, for whoever
looks into a note that never showed; nothing reads it.

`/harness restart` is the same restart, now, at a moment its person
chose, so it goes even while they are at the window: the one way an
orchestrator they always watch takes such an install. It is still
refused mid-turn, with no holder, or with a background job out that
can't go with it, and says why: a bash call within its watch goes
with it (park-workflow's README says which jobs hold). Neither restart waits for parking to be on;
`PI_PARK=off` and a line `stay` in the park switch hold the one
nobody asked for, and not this one. An orchestrator's sessions at
work don't hold a restart
back as they hold a park: it comes back in seconds as the same peer,
and what they send meanwhile waits in files it reads as it starts.

## In a Host

`loaded/<pid>` is one per process, and a tree is swapped in through
pi's shared settings. In a multi-session host either would act for
every conversation at once, so a hosted conversation asks its host to
reload it instead (`hosted.ts`). The `reload`
tool queues the request in the conversation's own slot; the end of
that conversation's run hands it to the host's `reload`, which reloads
that conversation alone and keeps its slots; and its new runtime says
the landing, as on plain pi. `/harness reload` asks the host at once,
and takes any request the agent left waiting with it. A tree is
refused, since every conversation loads the harness from the install
the host runs, and a host that can't reload a conversation has both
refuse, saying why. A reload reads that install from disk again, so
once pi-packages moves it a reloaded conversation runs the new
version while the others keep the old one until each reloads: an
install swap reaches a host one conversation at a time. Each
conversation follows the install with a follower of its own, kept in
its own slot and stopped when it closes, so when the install moves it
asks the host to reload it between its runs, spread by its id as
plain pi's sessions are, with or without a screen attached. Its new
runtime says "Reloaded between runs, because the install moved". A
reload the host fails is said once and tried again ten minutes later.
Before its host is asked the conversation says that it goes, as
plain pi's does, and what the host answers ends its record: that it
landed where the new runtime took the landing, and otherwise why the
host could not, that it left the reload untried for a carry or a
move, or that the code it loaded took no landing, which is then
dropped so the conversation may go again.
The host's own code and pi's runtime move only when the host restarts.
Each conversation's load still writes
`loaded/<pid>`, so pi-packages keeps the version the host runs, but
none takes it back and no exit listener is added: one conversation
ending must not take it back for the others, and pi-packages removes
a file once its pid has ended.

## Load Check

`lib/internal/reload/load-check.ts` starts pi in RPC mode with
nothing but the package (`--no-extensions`, then `-e <root>`), asks
for its commands, which needs no model, and closes stdin. pi exits 1
naming every extension that failed to load. The whole package takes
about 13 seconds.

`pnpm load-check` runs the same check the way a person who installs
the package would: it copies the files git would hand pi, installs
them with pi's own command for a git package (production dependencies
only, peers not auto-installed), and loads the copy. CI runs it as
the `Load (pi)` job, so a runtime dependency in the wrong list fails
a pull request rather than a laptop. `node scripts/load-check.ts`
without `--production` loads the checkout as it stands.
