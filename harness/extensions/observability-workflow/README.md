# observability-workflow

Records first-class run telemetry for subagent and council
fan-outs, so you can answer how a run did and what it cost
from real data rather than by re-parsing CLI args.

## What it does

- Registers a recorder sink that the fleet dispatcher and
  the council runner emit into as each subagent finishes.
  The parent session is the single writer.
- Persists one row per subagent (model, persona, verify
  outcome, retries, warnings, token tiers, proxy-reported
  cost, start time) into a SQLite table in this extension's
  own state directory, kept separate from the memory store.
- Surfaces a compact session figure on the status line
  (recorded run count and session cost).
- Exposes the `observe_runs` tool. Pass a `runId` to
  summarize one run; omit it for a recent-runs digest plus
  the weekly per-model and per-persona trend rollups. No
  slash command; the agent calls the tool when asked.
- Adds each run a session records for its hypha to the table
  this machine keeps beside the hypha's record,
  `attachments/runs-from-<machine>.json`
  (`lib/internal/carry/shared-runs.ts`), which rides the
  record to the hypha's other machines as a machine's notes
  do. A session writes the table once in 60 s at the most
  (`KEEP_EVERY_MS` in `beside.ts`), the runs recorded
  meanwhile in the one write, and once more as it ends: the
  table is written whole, and a worker's is then taken home
  whole. A session reloaded or begun again counts its 60 s
  anew, and one killed inside them leaves the runs that
  waited out of the table.
  A room's own table goes with the room, so until this a
  round run on a room was never seen at home, and a room's
  session asked how a round at home did found nothing. Each
  machine writes its own file and reads the others'.
  The record rides one way to a room: home takes nothing a
  worker writes into it, so until 4 December a room's table
  still never reached home. A room now puts its table in its
  node's outbox as well, each time it writes it (the hypha's
  scratch, `handover/outbox/runs-from-<room>.json`,
  `lib/internal/carry/runs-outbox.ts`), which home's node
  takes into its own scratch for the hypha,
  `outbox.from-<room>/`, for a room home's config lists.
  Home reads that one file there and nothing else, as the
  table of the room its folder names, marked as sent home.
  The folder is believed by its name, and more than the node
  writes a hypha's scratch, so such a table only adds a
  claim: it never stands in place of a table of that name
  beside the record, both are read where both are there, a
  run both hold is summarized from the one beside the record,
  and a digest lists the tables beside the record first. A
  room checks its rows as home will and says, on the room,
  where home will leave its table unread.
  It is held tighter than a table
  beside the record, since a worker may run on a machine
  others administer: every word of every row is letters,
  digits and `. _ - / :`, and a file with one that isn't is
  left out whole (HBZALA's ruling, R-room-run-table-read-at-home).
  `observe_runs` summarizes a run this machine doesn't hold
  from the table of the machine that does, saying whose file
  it is, and lists what the other machines keep after its own
  digest, in none of its figures: a file is what its writer
  says. A row says how a run did and what it cost, never the
  folder or the repository it ran in, or the subagents'
  sessions. A review round's row from a worker also names the
  change it read, by its repository's key and its id in those
  same letters, so a round run on a room can be tied to its
  change at home; a checkout no host claims is keyed by its
  folder, so its rounds name none, and a machine a person
  sits at writes none, since its table goes out to rooms. A
  file
  holds 2,000 rows at most, the oldest dropped and counted,
  and one that isn't a machine's table for the hypha is left
  out whole and named; what one reading takes no more of (64
  files opened, 16 tables, 8 unread named) is counted and
  said, so a run found nowhere isn't taken for unrecorded.
  A run's id is letters, digits, dots, dashes and
  underscores, and the runs of the three machines written
  last are named. A machine keeps the rows of its own file
  that are runs however else it reads, and writes the rows
  recorded while a write is under way together, under a lock
  of its own. A run goes to the hypha its session was on as
  it was recorded, and a link or a file too large in this
  machine's place is written over, following nothing, while
  a file that can't be opened is left as it lies. Keeping
  a run fails nothing: what went wrong is logged to the hypha
  once per change and said in the digest until a run is kept,
  a run no file may hold said apart from a record that takes
  none, and a lock this machine can't take apart from a
  record it may only read (`beside.ts`).
- Keeps each model call's timing and each typed message in
  the session's own log, as entries the model is never sent
  (`timing.ts`). After each assistant message, a
  `harness-call` entry names the call by its request's start
  (`of`, the message's `timestamp`) and says when its turn
  began (`turnAt`), how long the harness took to ask
  (`preparedMs`), and from the request to its first token
  (`firstTokenMs`) and to its end (`durationMs`). pi hands
  extensions the message before it saves it, so the entry
  lands just before the message it times. At each message
  the person types, in the terminal or over RPC, a
  `harness-typed` entry says when Enter was pressed (`at`),
  how it was queued mid-run (`queued`, steer or followUp) and
  its length (`chars`), to match it to the user message pi
  saves on delivery. A message an extension sends, from the
  mesh, a steer or the launcher, is never marked. A prompt
  passed as the session started, which pi sends as it sends a
  typed line, gets a `harness-start-prompt` entry instead
  (`at`, `chars`), so the typed mark says only what was typed
  in the session. On a plain pi that is the first idle line
  from its terminal side, where its command line gave it a
  message or a file, and each later message of that command
  line once, in its very words, until an idle line in other
  words; a reload does not start the looking over. In a
  hosted conversation it is the first words its host hands
  on. What was piped in with no prompt on the command line
  stays marked as typed.
  Nothing reads any of the three back in the process, so a
  kept view or a rollover leaves those from before its first
  kept entry in the log, with the turns they time.
- Says how each line the person typed into a run left pi's
  queue (`queued.ts`). pi saves a queued line only when a run
  is handed it, so one that left any other way left no trace.
  Each such line ends in one `harness-typed-left` entry, as it
  leaves: `how` is `handed`; `drawn-back`, where pi's own call
  emptied the queue, which the person's key makes (the key
  that brings queued lines back to edit, Escape, a walk to
  another branch) and which puts the lines in the editor; or
  `dropped`, with `why` and `by`, where a program of the
  harness stopped the run and so emptied the queue (`by` is
  its extension's folder), the session ended or was replaced
  with the line still queued (`by` is `session-end`), or it
  was gone when the next load of the harness looked, handed
  or lost (`by` is `reload`; a reload itself keeps the queue
  and writes nothing). The entry holds
  when it left (`at`), when Enter was pressed (`typedAt`, the
  `at` of the line's `harness-typed` entry), the queue it
  waited in (`queued`), its length as typed (`chars`) and its
  sum under the machine's key (`ref`), the name the line's
  other records go by, and never a word of it. A line drawn
  back and sent again longer is two lines: a reader pairs
  them. An extension's or a peer's queued line writes none,
  nor does a typed line an extension took at Enter. pi tells
  extensions nothing of its queue, so this listens to pi's
  own session and wraps its `clearQueue` while the load
  lives; a pi whose session it can't find gets one
  `harness-queue-unheard` entry and no other. A program
  stops a run through `stopRunAs`
  (`lib/internal/session/run-stopper.ts`), which is how its
  name is known as the queue empties, and
  `tests/package/code/a-run-is-stopped-by-name.test.ts`
  holds every extension to it. A line dropped at its
  session's end that the next start finds queued again, as a
  host that carried it over a restart shows it, is taken up
  as that line, and its next leaving writes a second entry
  with the same `ref` and `typedAt`: a reader pairs the two
  and counts no drop. Not heard: a line typed while pi
  compacts, which waits in a list of pi's window, with no
  typed mark until the compaction ends and pi sends it on.
- Has a worker machine count its own finished day of idle
  cells (`idle-day.ts`). A worker machine runs no daily
  measure, so a session there that ends a run where a closed
  UTC day of the last seven isn't counted starts
  `scripts/idle-cells.ts --sums` for the newest such day,
  apart from itself; the day before today is left ten
  minutes to settle. Seven days, as far back as home asks a
  machine, so one quiet for a day or stopped and started
  again still says the days it slept through. The count
  writes the day as a few sums to `idle-day/<day>.json` in
  this package's state: numbers, a date, a time and the
  machine's name, under 2 KB, from where a machine's day is
  taken home and summed by home's count. The same run then
  writes the machine's waits on one named cell or machine,
  over the seven days ending with that day, to
  `counts/<day>/waits-on-one.json`, and the asks that reached
  the person on that day to `counts/<day>/asks-reached.json`,
  where a run asked from another machine reads them, and
  says beside the sums which of those it offered, written or
  left out (`idle-day/<day>.offered`). A session keeps the
  harness it began on, so the day before today is counted
  again where its sign names fewer than a close now offers:
  an older harness counted it. A marker beside the
  file claims a count under way, so sessions ending together
  start one; one half an hour old was left by a count that
  died and is taken over by one session alone, and after
  three starts the day is given up. What a count prints is
  kept in `idle-day/<day>.log`, and one that runs past ten
  minutes ends itself. A machine given back before a day
  closes never says that day. Where each session has a home
  of its own, each counts and keeps only its own. At home
  nothing here runs: the timer counts there.
- Rolls rows older than the 30-day retention window into
  weekly summaries lazily at session start, so long-term
  trends survive while per-run detail ages out.

## Design

The queryable core lives in core's `observability` (the store,
the record mapper and the rollup logic) and is unit-tested
through its public API. This extension is thin wiring: it
opens the store, registers the recorder, contributes the
status line, registers the tool, and runs lazy retention.

Cost accounting depends on the subagent usage-accumulation
fix: each `message_end` carries one request's usage, summed
across the run, so the recorded cost is the true total.
