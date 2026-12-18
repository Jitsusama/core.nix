# Job Workflow

Hosts background work: work a tool hands off so it can return at once,
whose result is said to the model when the session can take it. The
editor stays yours while the work runs, and the model hears about it
without you typing anything or it polling.

In the code each piece is a job. What the model and the person read
names it by what it is: a background command (a shell command handed
off), a background fleet or a watched review round, and "background
work" for them all, since the machine's glossary keeps "job" for work
run below the desktop. The tool keeps its name, `jobs`.

## How a Producer Uses It

```ts
import { findJobHost } from "agentic-harness.pi/jobs";

const host = findJobHost(pi.events);
if (!host) return refuse("background jobs need job-workflow loaded");
const job = host.start({ kind: "subagent", label: "three lanes" });
run(job.signal).then(
	(output) => job.finish({ summary: `${output.brief}\nFull output: ${path}` }),
	(error) => job.finish({ summary: String(error), failed: true }),
);
job.onDelivered(() => progress.dispose());
return `Started ${job.id}; the result will arrive on its own.`;
```

The host is found over the event bus, so a producer never imports this
extension. Stop the work when `job.signal` fires: the person stopped
it, or the session ended.

A summary is said whole up to 4,000 characters. A producer keeps its
own under that and names the file the rest is in. One that doesn't is
cut in the middle, its first and last 2,000 characters said around a
line counting what was left out, since a summary opens on how the work
ended and closes on where the rest is kept. The cut once kept only the
start, which took the file's name off the summaries long enough to
need one. A call handed to the background fits its own end to 3,600
characters (`finishedOutcome` in `lib/jobs/hand-off.ts`): its status,
its last forty lines cut from the front where they are long, and last
the file all of its output is kept in, which it keeps whenever either
the count or the length of the lines leaves some out.

A producer that held what its work said gives it too, as `said` on the
outcome: how it ended, the end of its output and that file. The
registry keeps it for the last sixteen jobs to end, past the result's
delivery, for the `jobs` tool's read.

The producers in this package are subagent fan-outs, started review
rounds, CI checks being watched, away mode's nudges and
[shell-workflow](../shell-workflow/), which moves a bash command still
running after a minute into a job of kind `shell`.
[codemode-workflow](../codemode-workflow/) moves a codemode script the
same way into a job of kind `codemode`, `review_ask` moves a round it
waits on, a council or a judge, into one of kind `review`, a fleet
waited on moves into one of kind `subagent`, and the work tool's push,
rebase, resume, restack and sync into one of kind `work`. All five
share the wait in `lib/jobs/hand-off.ts`.

## A Line Typed During a Run

pi reads a line the person types during a run only once the reply has
streamed and every call in it has ended, so on 11 November such lines
waited up to 101.6 s. While one waits, pi's working line says what it
waits on ("Your message is read once bash ends"), and the extension
says on the bus that a line was typed (`lib/jobs/steer.ts`). A call
running through the shared wait then moves to a job two seconds later
rather than at the minute, so a quick call still answers for itself.
pi's own working line comes back once the line is read or the run
ends.

Read is not answered: on 4 December a line the model had before it 8 s
after it was typed was answered 108 s later, after six more tool calls
of a run a mesh message had woken. So the model is told behind the
line to answer it first, in one line, before any further tool call,
and then to do what it asks or carry on (`answer-first.ts`, over
`lib/internal/session/said-behind.ts`, which the standing's note
stands behind a line by too, behind this one where a line has both). That is
a hidden message placed right behind the line in what each request
sends, from the request that first carries the line on, so the two
are read together whether pi reads every steer at once or one a step
(`steeringMode`), and a line pi never reads is told of nowhere. The
session records the line's time as pi reads it, with the words placed
behind it (`typed-line-answer-first`), and a session that comes back
places them again as recorded, from every branch of its log, so each
request opens as the last did and the provider's cache holds, even
once the instruction is reworded. It is never added to the system
prompt, which would rewrite every session's cache, nor to the
person's own message. The log holds the record, not the message
itself.

Three kinds of line are told of nowhere. One pi reads in words that
aren't those typed, as a prompt template's or a skill's, holds a
file's words, not the person's. Words under the harness's header or
in a peer's frame are no line of theirs, though the editor sent them.
And a line read by a process that never heard it typed, as one a
host's restart cuts between the two, is read as it was before.

A line queued to follow the run, or one an extension or a client
sends, such as a mesh message, changes nothing. Talk from the launcher says the same in
its own frame ([mesh-workflow](../mesh-workflow/)).

## When a Result Is Said

A result goes out as a prompt, through `pi.sendUserMessage`, and only
when nothing else is under way:

- **Into a run, not behind it.** A user message queued behind a run is
  what Escape puts back into your editor, so a result there would land
  in your draft. So during a run a result is steered in as a custom
  message instead, read after the tool calls in flight: no draft gets
  it, and it starts no run of its own. On 9 November a council's end
  waited 17 minutes behind one long run. One the run didn't read is
  said again once it settles.
- **Not during a compaction.** pi refuses a prompt then. Idle is pi's
  own `isIdle()`, asked each time rather than tracked from events, so
  no missed event can leave the outbox waiting forever.
- **Not as a stopped run settles.** A compaction stops the run it
  interrupts and waits for the session to go idle, and pi starts a
  prompt sent as that run settles first. So a result a stopped run
  didn't read waits for the next tick, a second later, by when the
  compaction is under way. On 9 November two sessions said one there
  and waited about nine hours to compact, from 180k to 740k.
- **Not while a prompt is on its way.** Between `input` and
  `agent_start` pi is still running `before_agent_start` handlers, and
  a second prompt then leaves a run Escape cannot stop. The outbox
  marks that window itself, for at most 30 seconds.
- **Not ahead of a start again.** On a worker machine a session
  with another harness laid starts again between runs
  ([reload-workflow](../reload-workflow/)), and a result said the
  moment its command ended made the session busy before it could:
  on 16 December sessions that always had a command out ran
  harnesses many lays old. So the outbox asks last, on the bus,
  whether a start again takes the moment (`startsAhead`,
  `lib/internal/session/restart-carries.ts`). While the session's
  follower answers yes the result stays queued and unsent; its quit
  writes it in the log as a carry's results are, and the next start
  says it, once. A follower that stays after all lets it go at the
  next tick, and nobody answering reads as no. A result steered into
  a run is not asked for.

It does not use a custom message with `triggerTurn`, because pi 0.87.1
started that run without `before_agent_start`, so it went out on the
base system prompt and rewrote the whole cache twice. pi 1.4.0 and 1.6.1
run the hook for it too; the outbox keeps the prompt path, whose
moments below it was built around.

Everything ready goes in one message, which opens with a line saying
nobody typed it and tags each result with its id, as `[j1]`. Older
code's `[job j1]` tag and header are still recognised, since a result
sent just before a reload is seen after it. A result leaves the
outbox only once a user message carrying its tag is seen in the
session, so a send that went nowhere is sent again at the next idle
moment rather than lost, and a result is said once however often its
producer finishes it.

## Taking a Result Back

A result that stopped being true while it waited can be taken back:
`job.withdraw()` drops it if it has not gone out, and answers false
once it has. Away mode uses this, so a "keep going while the user is
away" message waiting for the session to go idle is never said after
the person came back.

## Stopping a Job

`/jobs` lists what is running and what is waiting to be said. Pick a
running one and confirm to stop it; the model is told it was stopped.
While any job runs, the footer shows an hourglass, `⧗`, with a
count once there is more than one. A finished job waiting to be said
is left off it: it is said as soon as the session is idle, and `/jobs`
lists it meanwhile.

The agent has the same through the `jobs` tool, which loads on
demand: `list` shows each job's id, kind, state and label, and `stop`
with an id stops a running one. It refuses an id the session doesn't
hold or a job that has already finished. The tool's answer is how the
agent hears of the stop, so no message follows it, and the job's end
is said on the bus at once, which lets go of the mesh's lease. A shell
job's stop kills the command's whole process group, so what the
command started goes with it. Killing the shell by hand doesn't: on 23
October a nix build, a grandchild of the shell, ran on after its shell
and direct children were killed, writing into a log a later job had
reused and holding a VM the machine queue counted free. The tool lists
and stops only its own session's jobs.

A job whose call stands at an approval panel is not hung, and its
state says so in place of `running`: `waits on the person's approval
of` and each guard that asks, or the panel's title where no guard
does. The tool's `list` and `read`, `/jobs` and the line that says a
call moved all read it (`waitsOn` on its job's spec, from the note
its work runs under, `lib/core/exec/call-asks.ts`). A script's call
met such a panel, the script moved saying only that it ran, and its
session stopped it and made the call again, which asked the person
twice for one thing. The same act asked again while the first asking
stands is refused, naming this job (`lib/guardian/asked-already.ts`),
and a stopped job's panel comes down with it.

`read` with an id says what a running background command has shown
so far: its last forty lines unless `lines` asks for another count, at
most 400 and 8,000 characters, with how long ago it last showed
anything new. It stops nothing and changes nothing, and every answer
ends by saying the result arrives by itself, so a read is not a way to
wait. A command handed to the background keeps what it last showed for
this (`shown` on its job's spec, `lib/jobs/hand-off.ts`), which a call
asks for by saying it `shows`. What is read is whole lines only,
scrubbed at each read as a stream's partial is, and stops short of a
private key whose end has yet to arrive: a stream's partial is replaced
by its settled answer, and a read's answer is kept. A script, a fleet,
a review round, an ask, and a job from before a reload or a move keep
none, and `read` says so. Before it a session could tell a long gate
going well from one stuck on its first step only by having the command
write a log.

`read` with the id of a job that has ended says how it ended, its last
lines under the same bounds, and the file all of its output is kept in
where its end message left some out. A job is let go once its result
is in the session, and a read then answered only that the session held
nothing by that id: on 18 December 2026 one machine counted five
sessions in a day that asked so, each just after an end message cut
short of its output's end and of the file's name. The registry keeps
the last sixteen ends for it, in the process that held the jobs, and
an older end, or one from before a restart, is refused with where to
look: its own message. A job the agent stopped says no end, and its
read says what it had said once its work is down, as it does for one
the person stopped. A fleet, a review round's watch and the like keep
nothing of what they said, and their read says so. A read of a
finished job whose result is still on its way says only that.

A producer can tell why its job's signal fired: `jobStopOf(signal)`
from `agentic-harness.pi/jobs` answers `person` for a stop from
`/jobs`, `agent` for a stop from the `jobs` tool and `session` for
the session ending. Most work stops either way. Work whose answer is
on disk can outlive the session, and a started review round does: the
session ending stops only the watching, and only the person or the
agent stopping the job stops the round.

## Hearing a Job End

When a job's work ends, however it ends, the host says so on pi's bus
as `jobs:finished:v1`, carrying the job's id, its kind, whether it
failed, and the `toolCallId` of the call it carries on for when a call
handed itself off. A job its closing session stops is said as failed;
one already finished is not said again. `onJobFinished(bus, listener)`
from `agentic-harness.pi/jobs` hears it. The mesh uses it to release
the heavy-work lease a bash call took, the moment the command handed
to a job ends rather than when the lease runs out.

## Asking What Runs

`host.running()` names the jobs whose work is still under way, oldest
first, by id, kind and label; a job finished with its result not yet
said is not among them. Away mode reads it at the end of each run: a
reply that only says it waits on one of them, such as "waiting on
j27", is sent back once to say where things stand
([away-workflow](../away-workflow/)). It is optional on `JobHost`, so
a host from before it reads as running none. A job whose work any
machine takes up now (its spec's `carry.anywhere`) is named with
`again: true`: a carry to another machine runs it again where the
session lands, so the mesh names it as no wait such a carry stops
and as one it loses nothing of.

## Through a Reload

A reload is not the session ending, and nothing a job runs notices
it. pi stops no process on a reload: it evaluates every extension
again in the same process, on the same bus, and only the old `pi` and
`ctx` go stale. So on `session_shutdown` with reason `reload` the
host parks its jobs, still running, with what waits to be said, in a
session cell (`carry.ts`): on plain pi the one `Symbol.for` key on
`globalThis` every version since v1 reads, and on a host one per
conversation, so one conversation's reload or close leaves the others'
jobs alone. The runtime the
reload starts takes them over on `session_start` with reason
`reload`, answers as the host, and says their results through its own
`pi`. Job ids carry on from where they were.

- **What is handed over is the registry itself.** A producer holds
  `Job` objects bound to it, from code the reload replaced, so the
  same objects keep working. Everything else is the new code's: it
  builds its own outbox, takes in the results still waiting and the
  ends not yet said, and has the registry report to it. Before 9
  November the old runtime's whole session was adopted, so a process
  ran the outbox of whichever version first built it, and #1101's
  steer reached no session started before it. A runtime from code
  before then can't hand off, and is adopted whole as it was.
- **A job that ends in between** has its result and its
  `jobs:finished:v1` held, and both are said once the new runtime
  has taken over, so the mesh still lets go of its lease.
- **Jobs nobody takes over within five minutes** are stopped, with
  the reason `session`, as every reload stopped them before. That is
  a reload onto code from before this, or one whose job-workflow
  failed to load. The key carries a version, and a change to what is
  handed over takes a new one.
- **A runtime pi replaced without making stale** hands its jobs
  over too. Two reloads that overlap both shut down the same old
  runtime, so the one the first starts is replaced but stays live,
  its host first on the bus. So a starting runtime asks on
  `jobs:yield:v1` for its session's jobs, and any runtime still
  holding them parks them for it. A registry from code before this
  never hears the ask; the reload workflow keeps its own reloads one
  at a time for that reason.
- **A report that comes again is dropped.** A runtime left live that
  way still holds its outbox, which never hears its report land and
  so sends it every thirty seconds until pi exits. Its sends come in
  through the session, so the live runtime turns away any job report
  the session has already shown, its history included, and no turn
  starts. Only an exact repeat of a report is dropped.
- **The registry stays the code that first built it.** A session
  that started before a registry method existed holds a registry
  without it for good, however often it reloads, so the newer code
  checks for the method before calling it. The `jobs` tool stops a job
  in a registry without `stopForAgent` through the person's `stop`: the
  work and its process group go the same way, but a message saying the
  person stopped it follows, and the tool's answer says so.

This is what keeps a 50-minute build, a fleet or heavy work waiting
its turn in the machine's queue alive through a reload: a bash
command runs under its job's signal, so stopping the job used to kill
the shell, and a job's place in the queue goes with its shell.

## Through a Rollover

A rollover carries the same conversation on in a fresh log, so its
jobs go with it. pi switches into the fresh log as it would resume any
session: `session_shutdown` with reason `resume` and the fresh log as
its target, then a new runtime, as on a reload. When that target's
header names the closing session's log as its `parentSession`, the
host parks its jobs for the fresh session's id rather than stopping
them, and the fresh session takes them over on `session_start` with
reason `resume`. A resume into any other log stops them, as before.

The mesh lets go of a session's heavy-work leases as it shuts down,
reload or rollover, so a carried job runs on without one.

## Through a Move

A move to a host (`/host`, or a wave) ends the pi and has the host
open its log, and a job used to die with the pi. So a move waited out
every job, and on 12 November a wave moved none of seven sessions,
each always running a command of its own.

Now a producer whose work lives outside the pi says how another
process takes it up, through its spec's `carry`, and only the jobs
without one hold a move. `/host` and a wave name those by kind and id:
`waiting first, as a fleet is out (j3: k7-read)`. When the pi quits
with a move note naming itself and a host, the jobs that can be
carried are let go unstopped, and a `job-carried` entry in its log
names each, with the results not yet said. The host starts the
conversation as `startup`, takes each job up under its own id, says
the waiting results, and leaves a `job-carried-taken` entry so a later
start doesn't take them again. A job taken up can be carried again.
A session that ends any other way, with results it hadn't said yet,
writes them to its log the same way, with no jobs, so the next start
says them: a call a pi took up and found ended was otherwise dropped
when a reopen replaced that pi a minute later.

- **Carried:** bash calls pi started itself, which keep their output,
  status and pid on disk (see
  [shell-workflow](../shell-workflow/#through-a-move)). The host says
  each one's end in the words its own pi would have. A call whose
  shell is gone with no status is said as lost, with its last lines,
  and is never run again.
- **Handed on:** review rounds, CI watches and background
  fleets (see
  [subagent-workflow](../subagent-workflow/#through-a-move)).
  Any other kind is
  offered on the `jobs:take-up:v1` bus (`lib/jobs/take-up.ts`) to
  the extension that answers for it, which watches on under the
  job's id (see
  [review-integration](../review-integration/#waiting-through-a-move)).
  A kind nobody answers for ends saying it can't be taken up.
- **Holding:** calls a `pi-spawner` that doesn't answer `keeps`
  started, and calls started before
  this ran; a fleet from a session with no id; a review watch
  that names no target; a model
  retry; a reload.
- **Run again on another machine:** a job whose spec's `carry` has
  `anywhere`, which says its work as any machine takes it up: a wait
  for word of a sense (see [mesh-workflow](../mesh-workflow/)), a
  bash call that is only a timer (see
  [shell-workflow](../shell-workflow/#a-timer-goes-to-another-machine)),
  a watch for word of a change or a Slack thread
  (`lib/mesh/unit-word.ts`), and a watch of a change's checks whose
  backend finds the change from its name (see
  [review-integration](../review-integration/#waiting-through-a-move)).
  An ordered carry to another machine leaves each in the
  `job-carried` entry it writes before the log is copied, unhanded,
  since its close stops the job here; the session's start where it
  lands offers the work on `jobs:take-up:v1` and runs it under the
  id it had, saying no end and spending no turn. A job taken up so
  is said on `jobs:taken-up:v1` with `waits: true`, so the mesh
  claims no lease for it whatever its label reads as. Such a job
  holds no carry that leaves the machine (`holds(carriable, true)`),
  whether or not its shell can be kept: the record runs it again.
  It still holds a move within the machine where its shell can't
  be kept, since nothing there reads the record.
- A signal ends the pi without its children, so a pi signalled during
  its move carries nothing.
- **Released:** a hosted conversation moving back to plain pi (a
  release, or item 11's rollback) carries the same way: in a host its
  note names the host's process, and its close is its own quit. The
  host spares each carried command as it reaps what the conversation
  started, by a `.carried` mark beside the command's kept files, and
  the plain pi opened on the log says its end.
- **Started again:** a plain pi its park watch starts again on the
  log it runs on carries the same way, with no move note, since a
  host adopts a session by one. The watch first asks on the bus
  whether this workflow carries at a start again, and holds for
  every call where nobody answers; then, as it arms the exit, it
  marks the process with the log that exit starts again on
  (`lib/internal/session/restart-carries.ts`). A quit of the
  session's own on that log carries, however long after, since
  that exit starts it again all the same; a signal's quit records
  each call cut off, and any other quit stops its jobs as before.
  A wait for word goes with that start too, taken up by the
  extension that began it ([park-workflow](../park-workflow/)).
  A room's seat following the harness its node lays starts again
  the same way, by the same ask and mark, and lets a wait for word
  go where a bash call still holds it
  ([reload-workflow](../reload-workflow/)); where it stays up after
  all, it takes its mark back. For a start a cell or the person
  asked for, that seat waits on no bash call: just ahead of its
  quit it asks this workflow to stop each its session has out
  (`stopped-for-start.ts`), as the agent's own stop does, so
  nothing is said of their ends, and is answered each command
  whole, as the session's log has its call, for the start to say.

## Through a Host's Restart

A shared host restarting itself onto new code waited out every
background job, and on 13 November neither work host restarted for
hours, since each always had a command running. Now the host tells
each conversation on its bus (`agentic-harness:host-restarting`) just
before it stamps the stop signalled, at its own restart and at any
other stop where it can keep bash calls, and job-workflow carries what it
can as a move does, recording only the rest as cut off. It says on the
bus what went (`jobs:carried:v1`), so the host can keep each bash
call's shell alive through its stop (see
[the host engine](../../host/engine/README.md)), and the next host
takes them up as a move's. Taking one up says `jobs:taken-up:v1`, so
mesh-workflow claims a heavy command's lease again until its end.

- **Carried:** bash calls, where the host has a jobs cgroup to keep
  them in, or runs its pi-spawners in scopes of their own.
  `holds(carriable)` names every other running job, which still holds
  the restart: fleets, codemode, review rounds.
- **Recorded:** a crash or a `kill -9` of the host carries nothing
  through the log. On 17 November systemd killed a host whose stop
  outran 60 s, and the next host ended four suites and proofs whose
  commands still ran. So each running bash job is also written beside
  its call's kept files as it starts (recorded.ts,
  `lib/internal/shell/kept-jobs.ts`), naming its session and its pi.
  Every reaper spares a recorded call while its shell runs, within its
  time limit and a day of its start, and the conversation, started
  again, takes up each one still running or ended with its status,
  under its own id, unless the pi that recorded it still runs. One
  whose shell is gone with no status was stopped or killed with it, and
  its files go unsaid; the cut-off notice names only the jobs no
  take-up brought back. A close for good takes a session's records
  back before it stops its jobs, and a call no conversation takes up
  is stopped by its host's look at strays once its time limit or a day
  has passed, saying so in the journal.

## When the Machine Ends a Session

pi resumes nothing on its own. A session restored after a reboot sits
at its prompt, though its run was cut off or a job it waited on died
with it, and after one reboot three sessions sat idle that way until
another asked them to carry on.

A signal, SIGTERM or SIGHUP, is what tells the machine ending a
session from the person ending it. When one ends the session with a
run or a running job under way, a `job-session-cut-off` entry records
which, and when the session is next started or resumed it is given a
turn of its own: when it ended, whether mid-run, and which jobs died
and will never report. An uncaught error ends pi with no signal, so
the record is left as it dies too, through the crash record's slot
(`lib/internal/session/crash-record.ts`). A session killed outright
writes nothing, so a log that stops on a tool call or its result is
read the same way. A prompt after the record, the person's or that
turn's, takes it up, so the turn comes once; so does an answer a run
saw through, since a session driven only by mesh and job messages
never sees a prompt. A kill after that is read from where the log
stops, not from the old record's time. The turn asks the session
to tell the cell that asked for its work, if one did, once, that it came back and what it carries
on with. A move back to plain pi that waited 5 minutes on a run ends
it and leaves the same record
(`lib/internal/session/cut-off-record.ts`), saying the move stopped it
rather than the machine.

On a worker machine, whose node can regrow a session, the turn waits
for the first read of the session's steer inboxes
([`nodes-word.ts`](nodes-word.ts)). Where that read holds the node's
word that it regrew the session, the word is said first in the one
notice, so the session reads what went with its old hold before it is
told to rerun anything; where it holds none, or nothing says the read
within 15 seconds, the notice is said alone. Elsewhere it is said at
once.

A call that stood at an approval panel as the session was cut did not
fail: its panel went down with the session, unanswered. Told only
that it was cut mid-run, a session made the same call again 31
seconds later, which asked the person anew while they were away. So
the record names each approval that stood, by its guard, its title,
the sum of its act and when it first stood ([`waited.ts`](waited.ts)),
and the turn says them: that the call did not fail, and to make it
again once where the act is still wanted. While the person is away
it says what the call does made again: one a guard asks is held for
their return and asks nobody, so it is made once and listed for
them; a panel no guard asks would ask them anew, so that call is not
made until they are back. Neither is offered another road, since a
way round a gate does the act on no yes of the person's. The session
that returns also keeps when each act first stood, whether or not it
is given a turn, so the gate that asks an act again says its first
start beside the new one and the person's list ages the ask from
there (`lib/internal/session/stood-before.ts`). A cut whose calls
waited on nothing reads as it did.

A session that rests on a question to you, or on a `Blocked:`, has
nothing to carry on with, so a turn given it there says its ask again
and, while you are away, is sent back over it. So a notice that names
a job that died or an approval that stood is offered first to the
session's landing ([`laid-at-landing.ts`](laid-at-landing.ts)). Where
the session rests on such an ask the landing lays the words to be
read with its next turn, in the one message its arrival line is laid
in where that line comes first, and the notice is never said: no turn
begins, and no job is named twice. Laid, the words say that an
approval asked before the session ended asks you nothing now, and
what its call does made again in a later run, said for you here or
away since the turn that reads them comes later. A session that rests
on no ask, and a cut that names neither a job nor an approval, are
told as before.

- A run cut off while such an ask stood, its call at a panel, is
  carried on only once something begins the session's next turn.
- A notice already handed to the outbox, as one kept back for a
  reload, is said from there whatever lands after it.

- A run stopped with Escape has settled before the session ends, so
  it is never read as cut off.
- A log from before this ran can't tell a signal's abort from Escape,
  so it gets no turn.
- A session killed outright while idle and waiting on a job leaves a
  log that ends where a finished run's would, so every running job, of
  any kind, is also noted by session with the pi holding it
  (running.ts). Started again after that pi has gone, the session is
  told of each noted job nothing took up as that job's own result,
  which starts its turn, and the note goes. On 17 November at 00:07
  five hosted conversations came back waiting on jobs that died with
  their host, and sat three and a half hours before this. One that an
  uncaught error ends leaves a record: on 11 November five lanes
  waiting on jobs died so and sat idle for two hours before that.
- Each note written or taken back is said on the bus as the session's
  waits (`lib/jobs/waits.ts`), and the host answers a starting peer
  that asks, so mesh-workflow says the same jobs in the session's
  presence. A node judging whether a lane is idle reads them there,
  across a link too, where it can't read this machine's notes.
- In a host no conversation hears an uncaught error: the host listens
  for the process itself.
- Closing a terminal mid-run sends SIGHUP, so that session too is given
  a turn when it is reopened.
- In a multi-session host a signal reaches the process, so every
  conversation it runs, and no conversation listens for one. The host
  stamps each conversation it stops `signalled` on that conversation's
  bus before its shutdown runs, and one the person closed `closed`
  (`SESSION_STAMP_EVENT`, `lib/core/session`); only `signalled` leaves
  the record.
- A host carries on the run it stopped, recorded or killed with no
  record, so a hosted session isn't told at once. The first run to
  settle with an answer after its return decides, read from its newest
  answer: one that is neither an error nor a tool call says nothing,
  one that is either is told the run failed, and one the person
  stopped or typed over is left to them. An answer stopped short with
  no word from them is no answer: a compaction's run starts again and
  decides, and one a peer's Stop or a bare Escape left, with no run
  since, is never told to carry on, since someone stopped it. A run that answers nothing,
  or answers only with the error its host marks as its own for a run
  durable never admitted, as one refused while it holds the carried
  run, leaves the carried run to come. The recovery's own ask again
  is the carried run, so its refusal is left unmarked and told as the
  run failing. A log from a host before that
  mark is read by durable's "is busy" words. The person is told apart
  by the automated header and by a steer's frame, not by where words
  came from, since the launcher's Steer comes through an extension,
  and a peer's or the machine's steer carries no automated header. A
  steer's frame is declared by whoever wrote it, so this trusts those
  who can write the steer inbox. A carried run waits its turn behind the
  others (107 took 805 s on 20 November), so a clock decides only for
  a run that never starts, after half an hour, looking again each
  minute while the session is busy. That includes a log the host had
  nothing to carry for, since no extension hears that. A reload while
  the wait is open, as a host's conversation takes when its install
  moves, goes on with it, by the clock it had.
- What the wait can't see: entries the recovery copies in from before
  the kill can read as the carried run's answer. An extension's
  prompt, such as a job's report, can't answer first: while the host
  holds the carried run it refuses that prompt as busy, which the
  wait passes over, or runs it inside the carried run, whose last
  answer then decides. A host without pi's runs-through-pi seam
  (`HOST_WANTED_SEAMS`) still says each run's settle, so the wait
  decides there as it does with the seam. Half an hour is no
  bound: a bigger restart's last turns can come later and are told
  they were cut off. A transient model error can draw both this notice
  and model-retry-workflow's retry.

## Limits

- **Commands end with a host that can't keep them.** Off Linux, or
  without systemd-run in the system's profile and a user manager, a
  host's pi-spawners run in its own cgroup, said once in its journal,
  and its stop ends what they run. A scope that fails to start is said
  the same way, and the host's spawners after it run unscoped.
- **A host's stop no longer ends what it keeps.** To end every command
  a host's spawners run, stop their scopes:
  `systemctl --user stop 'pi-spawner-*.scope'`.
- **Nothing else outlives the session.** A new session, a resume of
  another log, a fork and a quit that isn't a move stop every job, with the reason
  `session`, and drop whatever was waiting, since a result belongs to
  the conversation it was started in. A job's work should write its
  output somewhere durable if it matters beyond the session.
- **A narrow race remains.** If you press Enter in the milliseconds
  while the outbox's own prompt runs its `before_agent_start`
  handlers, pi refuses yours as already processing a prompt. pi's own
  resume after a compaction has the same window.
