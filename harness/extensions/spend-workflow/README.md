# Spend Workflow

The one place in this package that reasons about money.

## Why It Reads Logs Instead of Recording Cost

Cost used to be counted by whoever needed it, which produced five wrong
answers in a row: fan-out spend undercounted two to threefold from a
parent tool result, compaction cost missed entirely because its usage
sits at the top level of its entry rather than under `message`, and a
corpus-wide total silently cut to a tenth of the truth by a shell
pipeline that stopped at the first unreadable line.

Deriving everything from the logs pi already writes gives one writer of
the truth and a ledger that can be thrown away and rebuilt whenever its
shape changes. Nothing here is a second record that can drift from the
first. One table is the exception, since its turns were logged on
other machines: what their sessions said they took (see
[Other Machines' Sessions](#other-machines-sessions)), of which a
rebuilt ledger hears each session's latest day only.

## What It Answers

The `spend` tool reports the overall total, or spend grouped by repo,
hypha, document, model, day, session, kind, thinking level or role.
By role it says what each kind of work cost and on which model: the
role each session was started under, then each role with each model
that answered under it (see
[The Role a Session Was Started Under](#the-role-a-session-was-started-under)).
Grouped by budget it quotes
spend-watch's bill alone, since only spend-watch reads which budget each
turn drew on; `/budget` says how the session's budget stands. Each slice carries its turn count and
its cost per turn, which is the figure worth watching: cost per turn is
97 percent explained by the context resident when a turn runs, and it
varies more than fivefold between subjects.

## The Weekly Audit

`spend` with `audit` answers "where did the week go, and what is worth
fixing" in one call, held against the week before:

- **Spend:** the total, and what share went on cache reads, cache
  writes and output.
- **Cache rewrites:** the `misses` view by cause, with what each cost.
- **Always-on context:** what every turn reads before the
  conversation, by repository and piece by piece (tool
  `declarations`, then each prompt section, such as `rules`, `skills`
  and `project_context`), read from each session log's first
  system message, since the ledger counts tokens but not what they
  were. A repository's weekly cost is its median session's size at
  about 2.8 characters a token, times its turns, at its own read
  price. A checkout whose path names no repository is listed by its
  directory. It also says how many sessions declared tools or
  sections again before their third answer, and the median size of
  what they declared, since the prefix keeps both copies until a
  compaction. From 3 to 4 November 2026 every session a hypha spawn
  started did, about 21,700 tokens a turn.
- **Hypha files read:** how much of each kind of hypha file
  (documents, READMEs, Journeys, the rest) sessions read with `read`,
  a share of every session active that week against the week before's,
  since a file read whole is paid for again on every later turn and
  `hypha show` answers in a fraction of it. Divided by every active
  session, not only those that read, so a busier week does not read as
  a worse one, and a week where most sessions stopped reading reads as
  better. Shell reads of hypha files carry no path in the ledger
  and are left out; the learning sensor counts those.
- **Failures:** the tools whose calls failed most, with their rates.

`scripts/measure.ts` gathers the same audit with no pi session, as a
timer does, beside the learning sensor's count, and writes both as one
report. It audits the last day against the day before, with the
sensor's last seven days day by day, unless `--week` asks for the
week. Only the tools that load on demand are left out, since only a
running pi knows which they are. A day's report holds the context
found through the network in the last whole UTC day (recalls a record
held) against the context questions cells put to a hub (who holds a
thing, why it is so; how a thing stands now is said apart), by what the
machine's mesh keeps (`scripts/context-count.ts`, which prints the
same for any day with `--day`). It ends by counting the
cells a cell started in the last whole UTC day, by the hyphae the
machine keeps and by its own record of tellings, and how many of them
came after their maker was told its work had outgrown one cell
(`scripts/splits-on-sign.ts`, which prints the same for any day with
`--day`), and then that day's overlaps between cells: the hyphae whose
sessions a harness told they share it and whether each said what it
holds, who found each overlap a cell settled, and how long a telling
stood before its cell said (`scripts/overlaps-day.ts`, with `--day`
too; `extensions/mesh-workflow/notes/overlaps.md` says what it reads).

## What the Spend Delivered

Joel, 12 November: "is every dollar giving me value." 16 December:
"every time i try we make tiny progress and then burn tokens on not
delivering anything." The ledger knew what each hypha cost and the
record of what each hypha proposed knew what it merged; nothing set
one against the other, or said whether a merge had reached a machine
he works at.

`spend` with `missions` sets them side by side, a row a hypha with
spend in the last seven days: its dollars in this machine's logs, its
dollars as sessions on other machines said them, and the changes it
landed in the same seven days by how far each has come. The hyphae
with nothing live come first, the one that spent most first.

A landing is **live** when it merged onto trunk no later than the
newest point of trunk held by the commit a machine is built from. A
machine whose configuration says that commit tells its node, and the
node tells every machine (`lib/mesh/built-from.ts`); GitHub's compare
of the trunk with the commit says which point of trunk it holds and
when that was made, asked once a commit and kept
(`lib/mesh/looks/trunk-held.ts`). A landing after that point is
**merged, not live**. Anything else is **not known**, never not live:
a change in a repository no machine is built from, a host that gave no
time, a node that didn't answer.

The harness is laid apart from a machine's system, so a change is held
against what it moved (`lib/mesh/looks/grounds.ts`). One that moved
only `harness/` is live once a living session on a machine he works at
runs a harness built from a commit that holds it, as the sessions'
presences say (`lib/mesh/code-run.ts`); a parked session counts for
nothing, and where no living session there says its code the change is
not known. One that moved none of it is held against the system, as
above. One that also moved the system, or whose files couldn't be read
whole, is live when both hold it. The head names the code each machine runs.

The report says what it can't see rather than leaving a row to read as
whole:

- Spend on other machines is each session's own count, as it said it
  on the mesh.
- The record of what a hypha proposed is kept on the machine its
  sessions ran on when they proposed. Each machine writes what it
  keeps for a hypha beside the hypha's record, as
  `attachments/changes-from-<machine>.json`, and a row reads the
  changes only other machines' files name after this machine's own
  (`lib/mesh/looks/changes-shared.ts`), standing as that machine
  said; the gathering itself writes this machine's file for each
  hypha that spent here. A row with spend said from a machine whose
  file isn't here, or says it holds less than its sessions proposed,
  or whose sessions called the proposing tool here while this
  machine keeps no change of theirs, reads "in part" and says which:
  it may have landed more than it says. A machine that is gone wrote
  no file, so its hyphae stay in part. The head counts the rows this
  machine's record is the whole of.
- A merge later undone by another reads as live once the machine holds
  both, and a machine's system holding a merge is not every program on
  it running it: a session runs the harness it started with.

A row counts a hypha's own spend and changes, so a lead whose work
was built by cells on hyphae of their own read as near nothing: on 18
December one lead's row said one change against some $558 in seven
days, with some 25 merged changes built for it on other hyphae. So
each row says `parent`, the whole id of the one hypha it is under: the
hypha its README names as leading it, else the hypha its asker's
address is the tag of, else the one the cell its work split from names
the same way. A tie adds no parent, so no row is counted under two. A
row with rows beneath it says `under`: what they spent and landed at
every depth beneath it by `parent`, its own left out, as counts and
dollars, and the report prints it as one line under the row. The head
counts the rows that are **unplaced**: those that name an asker or a
maker no hypha this machine keeps answers to, and those of hyphae
under each other in a loop, each of which is counted once and says
what is under it as not whole
(`lib/internal/spend/missions-under.ts`).

What those figures get wrong:

- A hub that started many cells reads their whole spend under it,
  whatever each was for.
- A hypha with no spend in the seven days is no row, so what it landed
  is under nobody; the rows beneath it still count under the rows
  above it.
- An asker or a maker is read as a hypha's tag, which a cell's address
  is only for a cell on its own hypha. A session on another's hypha
  names that hypha, never one of its own, and one that signs with its
  session's address names none.

It asks GitHub how the pull requests of those hyphae stand where this
machine has not read them or read them as open, four asks at the most,
since a hypha whose sessions have ended has nobody asking any more.

The daily measure prints the same rows as a section and keeps them as
data, a file a UTC day in the state directory's `missions/`
(`scripts/missions.ts`): what the rows came to, what live was held
against and every row with its `parent` and `under`, and `unplaced`
at its top, for a surface to show and for one day to be held against
the next.

## Disk Is a Cost Too

`spend` with `disk` reports what each hypha holds on disk, heaviest
first: its scratch folder and the trees it scaffolded, never its record.
A finished hypha's scratch folder is counted as able to go now. Trees a
finished hypha left behind are named apart, since their release was
refused for work not yet safe, and only a release may take them. Trees
hyphae adopted are your own checkouts, so they are measured once each
and never counted as any hypha's to free.

It walks directories with `du` at the lowest priority, one path at a
time, under one 60-second deadline; a figure the deadline cut short is
said as "at least". It reads no ledger, since disk is a standing amount
rather than a flow of turns.

## So Are CPU, Disk I/O and Memory

`spend` with `resources` reports the CPU time, the bytes read from and
written to storage, and the most memory pi held, for each hypha's
sessions, heaviest CPU first. CPU is split between pi itself and what
it ran: the commands, builds and subagents it started.

pi's logs hold no such figures, so this is the one thing here that is
recorded rather than derived. At every turn's end, a session with a
person at it reads the kernel's counters for its process (about 11 µs)
and appends what was used since the last turn's end to a file named
after its session log, under `observability/resources/`. It records
no hypha: the report asks the ledger which hypha that session's turns
were booked to at the time, so money and machine time follow one rule.

A file is kept ninety days past its last write. The keeper's pass
takes away each one older, a plain `.jsonl` file directly in that
folder and nothing else, so the folder holds the sessions of the last
ninety days and not every session a machine ever ran. The report says
so, and says the day its figures begin.

In a shared host, counters belong to the process rather than a
conversation. Each hosted turn end advances one shared baseline and
writes a sample to a host log, named by host key and process identity.
The report gives each host its own row, never distributing its CPU or
memory over hyphae. Its load count includes conversation starts and
reloads. Plain pi keeps its existing session files and format.

On Linux the counters include every child pi waited for, wherever it
ran, so a build run through bash counts in full once it exits. They
miss work a daemon does for pi (a `nix build` runs in nix-daemon), a
command still running, and the memory children used. Elsewhere, only
pi's own CPU and memory are counted, and the line says so. Subagents
record nothing themselves, since their use lands in the session that
started them.

## Coverage Is Part of Every Answer

An aggregate that cannot say what it missed is not evidence, so:

- Turns that carried no usage are counted but never priced at zero. A
  turn whose provider died cost an unknown amount, and pricing it as free
  cannot be told apart from a turn that was genuinely free.
- Spend whose session named no repo or hypha stays a visible slice with
  its share named, rather than being dropped by an inner join. Only a
  quarter of logs name a hypha, so hiding the remainder would make every
  hypha's share a fraction of a total that excluded most of the money.
- Unreadable lines are counted and reported, never fatal.
- Every figure is priced as pi priced each request, which is list price
  for most models and not the bill. The report says so under the total.
  Reconciled against the AI Proxy for 2026-08-23 to 09-22, the bill was
  $26,597 against $30,485 of these records: contract discounts, not
  missing tokens.
- Where spend-watch is installed, a report also quotes its bill, which
  is billed where a feed gives one, under a heading saying which
  figure it is. It covers a period (`period`, 30 days unless named) and
  the same grouping where spend-watch has one (repo, hypha, model, day
  or session); a row it worked out rather than billed reads "about".
  Without spend-watch, or when it doesn't answer, the report is the
  ledger's alone.

## The Budget on the Footer

A budget is whose money a request spends: a Claude plan, the AI proxy's
cap, a team's token. The footer marks that the session spends one, and
once its nearest allowance passes its warning, how much of it is used;
the budget's name, its standing in its own unit and its reset are in
`/budget`, since a footer says marks, never words:

```
󰚩
󰚩 84%
```

The mark is AI spend's, the robot the desktop's spend notices sign with,
dim while there's room, the warning colour past the allowance's warning
(80% where its feed sets none), and the error colour once it's spent or
a turn is refused. The budget is
the one that claims the session's provider (the Claude plan claims
`claude-code`), else the one the session draws on by name (its hypha's,
or one inherited in `PI_BUDGET`), else the machine's default, which shows
only once it warns. Under Claude Code the plan's windows come from what
the provider said after the last turn, so they move with each turn.

`/budget` shows every budget nearest its end first, each allowance with
its reset, what this session spent and on which, and all AI spend in
billed dollars. Both read `spend-watch budgets --json`, asked as the
session starts and after a reply at most once a minute. Without
spend-watch, a budget the session chose shows its mark alone, the default
not at all, and `/budget` gives the ledger's list-price figure, saying
that it is one.

## Indexing

Session logs are append-only, so a log whose byte length has not changed
since the last pass is not read again. A routine pass costs seconds; a
full corpus of 1,167,000 lines takes about 80 seconds.

Logs are streamed a line at a time rather than read whole. The largest
log here is 1.2 GB, past the ceiling on a JavaScript string, so anything
reading a file in one piece cannot open it at all. The sizes are saved
after every log, so a pass cut short keeps what it read.

A pass reads the logs in pi's store one folder deep, each in a folder
named for the folder its session worked in, and each plain file lying
directly in the store, where a host given the store as its session
folder keeps them. The week's audit lists its logs the same way. A log
at the store's top behind a link is passed by, and no folder deeper
than one is listed. A pass over a store that stands and can't be listed
fails, saying why; the audit reads such a store as holding no logs.

### The Role a Session Was Started Under

A session may be started on a role in a model's place: a name for the
kind of work it is for, which its machine resolves to a model. pi
writes what a new session was started on as its log's first
`model_change`, and a role there is a model of the provider `role`, so
the log already says it. A session may be handed a kind of work in
its seed instead, naming no model: its log opens on the model its
machine starts any session on, and the entry its move writes before
its first request, `started-on-role`, says the kind's role, whether
or not the machine had a model for it. Only an entry that says the
kind is read so: a start on a role writes one too, saying none, and
may write it after answers. A pass keeps either on the
session's row of the ledger, as `sessions.role`
([`roles.ts`](roles.ts), over `lib/ledger/role.ts`):

- **Read from the log's head, once.** After its logs are read, a pass
  reads the first lines of each log whose session's row holds no word
  of a role: up to a first `model_change` that names a role, the
  entry of a start handed a kind, or the first answer, whichever comes
  first. What they say is kept and never changed, so a log is read
  for it once. A log that holds none of them yet is read again by the
  next pass, and so is one with a line before them that will not
  read, which may have been the start itself.
- **No further than the head.** A head is a log's first 64 KiB, read
  four at a time, and pi writes what a session was started on within
  the first of them. A log that has not said by the end of its head
  was started under no role, so no pass reads a log whole for this.
- **Three things a row can say.** A role's name; the empty string for
  a session started under none, as one a person opens on a model by
  name is; and null where no log was read for it. Spend by role says
  `no role` for the last two alike. On a machine where no session was
  started on a role, every slice says `no role`.
- **Not read by the scan of a log's turns.** A scan carries on from
  where the last pass stopped and never meets the head again, and an
  idle pi runs passes on the harness it started with. So a session
  whose log's head an older harness read, or that ended before this
  was kept, still gets its role from the first pass of a harness that
  keeps it, while its log is on disk.
- **A log that continues another's says its history's role.** A rolled
  log and a fork open with the entries of the log they continue, its
  first `model_change` and the entry of its start among them. A turn
  both logs hold is in the
  ledger once, under whichever log gave it first, and both say one
  role, so spend by role counts it once and under that role.
- **On the session's row, in either shape.** The column is added where
  a ledger lacks it, as a turn's later facts are, and the ledger's
  shape number does not move. A session's row is never shed, so turns
  rolled into a row a day still read under their session's role.

Where it stops:

- A copy started on another role than its history's is counted under
  its history's role, its own turns too.
- A session handed a kind of work says its role in the entry of its
  start alone. A pi still running a harness that keeps roles and is
  from before that entry was read keeps no role for such a log where
  its pass reads the head first, and what is kept is never changed.
- A log whose history held an answer before any `model_change`, as a
  pi from before the start was written leaves it, and named a role
  later, rolls into a log that opens on that role. Its own turns are
  counted under it, and its history's under none.
- A ledger that can't take the roles fails the pass, as one that can't
  take a turn does. What the logs gave stands, and the next pass reads
  the roles again.
- A session whose log is gone before any pass read its head stays
  under `no role`.
- A ledger numbered, or taken back, by a harness from before this
  loses its roles. They are read again from the logs still on disk.
- What a fleet's subagents spent, the bill spend-watch states and what
  other machines' sessions took are not cut by role.
- A session started under no role is not sorted into one by what it
  did.

### The Role a Session Was Moved To

A session started on a role other than `build` may be moved up to
what `build` runs on at a compaction, once (`model-roles-workflow`,
A Move up at a Compaction), and its log says so in an entry,
`moved-on-drift`, stamped as it is written. A pass keeps the move on
the session's row as `sessions.moved_role` and `sessions.moved_at`,
and spend by role books each turn stamped at or after `moved_at` to
`moved_role`, and the turns before it to the role the session was
started under (`keepMoves` in [`roles.ts`](roles.ts)):

- **Read on, not from the head.** The entry lies wherever the log
  stood at the move. After the roles are kept, a pass reads the log
  of each session started under a role other than `build`, whose row
  holds no move, from where the pass before stopped to its last whole
  line, and keeps how far that is as `sessions.moves_read`. Only a
  line that holds the entry's name is read as an entry.
- **A bounded amount a pass, newest first.** A pass reads 16 MiB of
  such logs at most, to the end of the line that takes it there, and
  the next reads on: the first pass of a harness that keeps moves
  meets every such log unread. It reads the newest logs first, by
  the names their sessions' starts gave them, so a move made today
  is kept ahead of the logs from before moves were read. A log with
  nothing added since it was read is not opened, the session's own
  work is let in between two logs, and a pass that is stopped reads
  no further and keeps what it had read.
- **Once.** A row that holds a move keeps it and its log is read for
  no other, as a session is moved once.
- **A log that continues a moved one's says the same move.** A roll
  keeps the entry as it was written, ahead of the fresh log's own
  turns, so those are all booked to `moved_role`.

Where it stops:

- The turn that wrote the summary which named the kind is stamped
  before the move and stays under the role the session was started
  under.
- Turns rolled into a row a day are stamped at that day's noon, so
  the day of a move older than sixty days is split at noon and not at
  the move.
- A ledger written anew by a harness from before this loses its
  moves and how far each log was read. Both are read again from the
  logs still on disk, from their tops.
- A session whose log is gone before a pass read its move stays
  under the role it was started under.

### Keeping It Current

The `spend` tool indexes before it answers, but readers outside pi (the
spend cards) read the ledger directly. On 10 November no session called
the tool from 10:19 to 18:55, so the cards showed figures more than
eight hours old as if they were current. So a pi also keeps it:

- Every five minutes, a pi with a person's session (or a host) looks
  whether the last pass is over half an hour old or failed. It runs
  one only when its session has had no run for two minutes, since a
  pass reads logs on its event loop. Subagents never do.
- A lease, `ledger-pass.lease` beside the ledger, lets one pass on the
  machine write at a time: the keeper's, the tool's or the daily
  measure's. Its holder marks it fresh every five minutes for up to two
  hours. A lease whose pid has gone, or one unmarked for half an hour,
  is taken over. It holds its holder's pid and then a word that claim
  alone wrote, by which a holder tells its own lease from a later one. A tool call that finds it held answers from the ledger
  as it stands and says so; the measure waits up to ten minutes first.
- A pass stops before its next log, or within the one it reads before
  writing any of it, when its session ends, keeping the watermarks of
  the logs it finished, so the next pass resumes there.
- Every pass that ends, the tool's, the keeper's or the measure's,
  writes `ledger-indexed.json` beside the ledger: `at`, `ok`, `by`,
  `pid`, `seconds`, `scanned`, `inserted` and `resumed`, with `refused`
  when a log was read whole against what it carried, or `error` when it
  failed. A pass stopped by its session's end writes none. A reader
  should treat an `at` over an hour old, or `ok: false`, as figures it
  can't trust, and say so.
- The stamp says all the pass did, since `inserted` counts new turns
  alone: `files`, `skipped`, `lines`, `unparseable`, `duplicates`,
  `insertedCalls`, `duplicateCalls` and `insertedDropped`, the
  `bytesRead` of logs, and in `readWhole` the ten largest logs it read
  whole, each by its name alone with its bytes, and `again` where the
  ledger had read that log before. A new session's log is read whole
  once, and where it copies another's history its turns are ones the
  ledger holds, counted in `duplicates`: until 11 December 2026 each
  cost a row nothing read, and the pass hundreds of MiB of writes.
  `bytes` holds the ledger's size and its
  write-ahead log's, each as the pass began and as it ended, for a
  failed pass too, and 0 for a file that can't be read. A failed pass
  says none of its counts, though the logs it finished are in the
  ledger.
- The rows nothing read stood in a table of their own, `sightings`,
  which a ledger opened by code before 11 December 2026 still holds;
  at home it was gigabytes. The keeper's pass takes it away
  ([`unread.ts`](unread.ts)), and no other pass does: the keeper's is
  the one pass every machine runs unasked, and it is told when its
  own lease is lost. A session still on the older code writes to the
  table until it ends, so the keeper notes the table's top row in
  `ledger-unread.json` beside the ledger, as `top` and `since`, with
  `seen`, when it last looked, and `stillMs`, the time it has watched
  that row stand still. Each look adds the time since the one
  before, an hour at most, so the days a machine slept count for an
  hour; the table is dropped once `stillMs` is a day. The drop frees
  the table's pages as they are, without writing over them first,
  and the ledger's file stays its size: the pages are used again as
  it grows. The line then reads `dropped`, when, with `pagesFreed`
  and `dropMs`, the milliseconds the drop took, its wait for the
  ledger's write lock included; these stay as the first drop said
  them, since no drop of a table that size was timed before one
  ran. A drop that never lived to count says neither, and a later
  drop of a table made again adds `droppedAgain` and no more. A look
  or a drop that failed says `failed` with why, and a drop is tried
  again at the next pass.
- A still row is a sign and no proof. A session on the older code
  that ran no pass in the watched day, or met only rows it had
  written before, reads as gone. Once the table is dropped its next
  pass fails with `no such table: sightings`, and where it holds
  the lease that pass's stamp reads `ok: false`: reload or restart
  that pi, which the stamp's `pid` names. One that opens the ledger
  afterwards makes the table again, empty, and the keeper watches
  and drops that one the same way. The drop is one statement that
  holds the ledger's write lock while it walks the table: a pass
  elsewhere that waits past its five seconds fails once and runs
  again at its next turn. No drop of a gigabytes table has been
  timed.
- The stamp holds the last pass alone, so each pass is also kept as a
  line of `ledger-passes.jsonl` beside it, newest last, held to
  256 KiB by dropping the oldest lines, by which a day of passes and
  what each did to the ledger's file can be read afterwards. That is
  over a week of a keeper's ordinary passes; a day of many `spend`
  calls keeps fewer days. A pass handed to several callers in one
  process is one line, under whoever stamped it first. A line past
  16 KiB is kept with `refused` and `readWhole` as counts and `cut`
  as the bytes it would have held; the stamp says them whole. Lines
  that are there and can't be read are left as they are, and that
  pass has no line.
- A dropped table, or rows taken out, free their pages inside the
  ledger's file and leave the file its size: at home it stood at
  15 GB on 16 December 2026, days after the table nothing read had
  gone. So the keeper's pass, once it has indexed and settled that
  table, asks how many of the file's pages are free, and once they
  pass half of it has the ledger rewritten without them
  ([`shrink.ts`](shrink.ts)). No other pass does, for the reasons the
  drop is the keeper's.
- The rewrite is SQLite's `VACUUM`, on a connection of its own: it
  copies the pages in use to a working copy, writes them back through
  the write-ahead log, and the file is cut at their end. The working
  copy is made beside the ledger, never where the process keeps its
  temporary files, which for a session is memory. It needs room for
  what the ledger keeps twice over, so the keeper asks the disk first
  and shrinks only with that and 256 MiB to spare; without it the
  line says the bytes it needs and the bytes there are.
- It holds the ledger's write lock for as long as it runs: 0.6 s for
  123 MB kept on a cloud machine's disk, and no shrink of gigabytes
  was timed before one ran. Readers read on. A pass elsewhere finds
  the lease held and answers from the ledger as it stands; a session
  that first opens the ledger meanwhile waits its five seconds and
  fails once. When the pass loses its lease or its session ends, the
  rewrite is interrupted and the file is as it was.
- What the last shrink did is `ledger-shrunk.json` beside the
  ledger: `at`, the file's `pages` before and after, the `bytes` of
  the ledger and of its write-ahead log before and after,
  `shrinkMs`, its wait for the lock included, and `truncated`,
  whether the log was emptied after it. Where a reader held the log
  back, the file is cut at the next checkpoint past that reader. A
  shrink that was due and didn't run adds `refused` or `failed` with
  why, and `tried`, under what the last one said; one stopped part
  way writes nothing.
- The write-ahead log's file is held to 64 MiB: each connection that
  writes the ledger cuts it back to that when a write starts it again
  from its top. Before, it kept the size of the largest pass that
  ever went through it.
- The run store beside the ledger, `runs.db`, is neither shrunk,
  swept nor shed: the spend watch reads it whole.

### Shedding What Is Old

The ledger kept every row it was ever given, and at home that came to
6.86 GB on 16 December 2026, most of it November's calls and turns,
against a bound of 4 GiB for the file and its log. No program reads a
call past thirty days or a turn past sixty (asked of each reader on
16 December), so those go ([`shed.ts`](shed.ts), over the ledger's own
`shed.ts`):

- **Calls past thirty days**: tool calls, the calls one tool made to
  another and dropped calls' marks. The table `calls_shed` keeps how
  many calls of each tool each day held, and how many failed.
- **Turns past sixty days** are rolled: one row a day, session, model,
  kind and quest stands for them in `turns`, their tokens and cost
  summed and `rolled` saying how many turns it is. Totals and spend by
  model, session, kind, day, repo, quest and role read as they did. What
  goes is the turn itself: a rolled row has no document, thinking
  level, run or cache facts, so spend by document or thinking level
  shows it in the unnamed slice, and `misses`, `cycles`, `runs` and
  `compaction_moments` hold nothing older, and a run that began
  before the sixty days reads from its first kept turn. Turns with no
  cost are rolled apart from those with one, so how many had none
  holds. A day is the machine's own, and a rolled row is stamped at
  that day's noon by the machine's own clock.
- **A row whose time reads as no day** (a log entry with none is kept
  with an empty one) is never shed and never turned away.
- **Never shed**: a session, a rolled row, a day's counts, and a
  session's days said from another machine.
- **A shed row does not come back.** The time rows were shed before is
  kept in `shed_marks`, moved with the first rows it speaks for, and
  a trigger on each table ignores an insert older than its mark, so a
  log read whole again adds nothing, on older code too. The cost: a
  log older than the mark that the ledger first meets after a
  shedding adds nothing either, and nothing says so. The session logs
  still hold every row: indexing them into a new ledger gives all of
  them again.
- **Into a new file, not out of the old.** Deleting a row in place
  rewrites every index page it stood on, and each page twice, into
  the log and then the file: at home on 17 December 2026 that cost
  the drive 167.8 GB for 1,678,000 calls, a hundred kilobytes a row.
  So a shedding takes no row out. It writes what the ledger keeps
  into a new file beside it, once and in order: the ledger's own
  tables, of the four it sheds the rows young enough to keep, by
  rowid and with their rowids, then what the old rows leave behind,
  then the indexes, and last every small table whole. A row older
  than its mark goes wherever it stands, behind younger rows too.
- **Checked before the ledger changes.** The new file must sum to the
  same cost over the same turns as the ledger, to half a cent and a
  turn, and pass `quick_check`. The ledger's tables must still be
  made as they were when the run began, and the four it sheds hold
  no row more. Otherwise the new file is removed and the ledger is as
  it was.
- **Put in the ledger's place by SQLite's own backup**, as one
  transaction of the ledger's. Not by renaming files: every session
  holds the ledger open for as long as it lives, and would go on
  reading and writing the file it had. Through the backup each reads
  the new ledger at its next statement. A checkpoint then cuts the
  file to its new size, so no shrink follows. The backup goes
  straight through with nothing asked, since the ledger is held
  against writers from its first step: a session that opens the
  ledger meanwhile waits five seconds and fails, and the record's
  `heldMs` says how long that was. A run ended anywhere before that
  transaction commits leaves the ledger as it was.
- **The fold is the run's own, and it says whether it was made.** The
  checkpoint's answer is read. A session that began a read before the
  backup committed holds the log, and the fold is asked again, twelve
  times at five seconds each. Held through them all, the ledger reads
  as the new file and the run is not whole: its record says
  `unfolded` beside `folds`, it keeps no `putIn`, and a fold made
  later by some session's close is written outside the run's cap. The
  next run of either kind that finds a log past 64 MiB folds it first
  under its own cap, saying `foldedFirst`, and is refused where the
  log is still held or the fold would pass the cap.
- **What a killed run leaves**: the new file, `ledger.db.shed`, until
  the next run removes it, and where it was killed in the backup a
  log as long as what the backup had put in, which the next run folds
  first. Its record then still holds `puttingIn`, written before the
  backup's first step: what else that record says is an earlier
  run's.
- **Nothing puts the old rows back.** A copy of the ledger taken
  before a run is the way back. The captures that earlier sheddings
  left in `ledger-shed/` are swept by nothing now.
- **Not carried into the new file**: `sqlite_stat1`, an
  `application_id` and an `AUTOINCREMENT` table's highest id. The
  ledger has none of the three.
- **Not on a machine the person works at until its disk's owner says.**
  No session runs a shedding there, at any cap, before that machine's
  disk owner has given a cap for it by the sha it runs.
- **By hand, under a cap**:
  `node scripts/shed-ledger.ts --cap BYTES [--minutes N]`. The cap
  is how many bytes the machine's drives may write while it runs, by
  the kernel's count of sectors over every drive that is a device of
  its own ([`drives.ts`](drives.ts)), so what else writes meanwhile
  counts against it. The run reads the count at each chunk of
  100,000 rowids and each index, between the reads of the new
  file's check and once after it, with what the new file holds
  written out first, since the count lags what the kernel still
  holds; it ends itself past the cap, and where the machine stops
  saying. Before the backup it adds what putting the new file in is
  weighed to write, and ends there if that would pass the cap.
  What can pass it: one ask's worth, which is a chunk, an index
  whole, one read of the check, or the gigabyte of pages a table
  holds until it is whole; and a backup that takes more than it was
  weighed at. It is refused with no cap, and on a machine that
  doesn't count what its drives write. A run that ends before the
  ledger changed has written up to its cap for nothing, and the
  script ends 3.
- **What putting the file in is weighed at** is what this machine's
  drives wrote for the last one, over that file's size, and never
  less than twice the file, which is its log and then the file. At
  home on 17 December 2026 the drives wrote 4.1 times the file and in
  a lab 2.03, for a cause not known; a run that weighed it at twice
  would have passed a cap of 24 GB unnoticed. A run that wrote the
  ledger anew keeps the file's bytes and what the drives wrote, from
  the last ask before the backup to the run's end, in
  `ledger-put-in.json`, and says them as `putIn` in its record. Where
  none is kept it is weighed at five times the file. What else the
  machine wrote in that time is in the figure, so a busy night's
  reads high and holds the next run to more caution.
- **By night, with nobody watching**:
  `node scripts/shed-ledger.ts --night [--minutes N] [--dir FOLDER]`,
  which nothing in the harness starts: a machine's timer does, where
  one is laid. It takes no cap and reads no sums. It begins only
  where all of these hold, and says which did not:
  - no night's try was begun in the twenty hours before, as
    `ledger-night.json` says, or in twice that for each try in a row
    that began and left the ledger as it was, up to 27 days: what
    ended one may end the next the same way, having written as much.
    A try is noted as such a one before it begins, so a run that is
    killed counts; one that shed the ledger sets the count to none,
    and one that wrote nothing, since it was refused or a pass held
    the lease, spent no try. A note from a time still to come holds
    nothing off;
  - the shedding is reckoned to give back 4 GiB or more, the line
    the disk's owner ruled a rebuild worth its writes at;
  - the drives are reckoned to write no more than its cap: the new
    file, and putting it in at what this machine's last one took. A
    run that would build its file and end at the last ask is not
    begun, and says `over`; a run by hand under a larger cap is
    then the way, and its figure is what the next night weighs by.

  What it is reckoned to give back is the ledger's free pages and
  the rows old enough to take, each at what a row of its table took
  with its index entries: at home 651 bytes a turn, 462 a tool call,
  347 an inner call and 176 a dropped call's mark, and in a ledger
  whose sessions are numbers, as a lab's made one measured, 400, 298,
  197 and 107. It reads low, since a ledger written anew also packs
  the pages it keeps, which at home was about a gigabyte of the four
  and a half given back. Its cap is five and a half times what the
  ledger is reckoned to keep and 6 GB beside, and it may take an
  hour unless told: the hour is asked between the run's steps, so
  one statement that hangs is ended by whatever started the run.
  It ends and rests by the same stops as a run by hand. It ends 0
  where it shed the ledger or rightly began nothing, which a pass
  holding the lease is; 3 where it was refused or began and the
  ledger is as it was; and 1 where it threw, which says nothing of
  the ledger: its record says whether it was shed. That record is
  `ledger-shed-night.json`, not the `ledger-shed.json` a run by
  hand keeps: an install from before the ledger was shed by writing
  it anew reads a record of that name with `tables` in it as leave
  to shed in place each day. A run that is killed prints nothing;
  `ledger-night.json` then says a try began, and the new file it
  left beside the ledger is counted as room by the next run, which
  removes it.
- **What it writes** is about three times what the ledger keeps: the
  new file, the log and the file, each in order, and the indexes'
  sort files, beside the ledger. A table's key is a hash its rows
  reach in no order, so its index is held in a gigabyte of memory
  until the table is whole and written once; past some twelve million
  rows in one table it no longer fits, and its pages are written many
  times.
- **`--agree`** reads the ledger's sums on either side: the whole,
  and spend by model, day, session, kind, repo and hypha, with the
  rows old enough to take. Each side is read with the keepers' lease
  held, so no pass writes the ledger between a read and the run;
  where the run never held it, both sides are one read of the ledger
  as it stands. It
  ends 1 where a sum came apart by a cent or a turn. `--dir FOLDER`
  sheds a ledger in another folder, as a copy of one is.
- **It refuses** without room beside the ledger for three times what
  the ledger keeps and 256 MiB, saying the figure, and leaves the
  ledger to a pass that holds the keepers' lease.
- **It ends where its machine says to** ([`shed-stops.ts`](shed-stops.ts)):
  when the kernel's reclaim has given up on a node, when the apps'
  memory stalled more than 100,000 us in the minute before, when its
  minutes are spent, twenty unless told, or the lease is lost. A run
  that ends so has shed nothing, and the record says why.
- **It rests** while the apps' disk wait, over the run's own last ten
  seconds, passes twice what it was in the five minutes before the
  run, which is as far back as the kernel keeps it, and never less
  than twice one percent. It reads the wait again each second,
  holding nothing, and goes on once the wait is under the bar; a wait
  that a minute of rests leaves there is somebody else's, and the run
  ends on it. The record says `rests`, how many and how long in all.
- **`ledger-shed.json`** says the last run: the times shed before,
  each table's rows, the file and log before and after, what the
  ledger kept, the room, the cap, what the drives wrote
  and which drives were counted, how long the ledger was held, what
  putting the new file in took, the
  process's peak memory and bytes written, its rests, the stops as
  last read, and `overBound` where the ledger keeps more than 4 GiB
  once shed. A run refused or failed since adds `refused` or
  `failed` to it, with why, and the next run takes that away.
- The reports over calls (`repeats`, `regret`, `verify`) and the
  payback's replay say the day they reach back to, and the total says
  the day turns stand rolled before.
- A grown log is read from where the last pass stopped. Beside the
  ledger, `ledger-resume/` keeps, for each log a pass read, the byte
  it stopped after and what its scan knew there. A pass trusts that
  only while the log is the same file (device and inode), at least that
  long, with the 4 KiB before it unchanged, and the carry of this
  code's shape; otherwise it reads the log whole and says why in
  `refused`. A carry no pass has written for two days is let go. On
  14 November 2026, before this, one pass read 1,210 MB whole to take
  in 29.9 MB of new lines.

### Numbering Its Sessions

Shed whole, a ledger made in a lab from home's counts still kept
4,779,659,264 bytes, over the bound of 4 GiB for the file and its log.
What is left is the shape: a session's id of 67 characters stands in
every row and every session index of the four large tables, and a
dropped call's mark is a row of its own. One change of shape takes
both out ([`number.ts`](number.ts), over the ledger's own `number.ts`
and `numbered.ts`):

- **Nothing runs it by itself.** No session, start or timer changes
  a ledger's shape, and opening a ledger never does. One command does,
  by hand: `node scripts/number-ledger.ts --cap BYTES [--minutes N]
  [--dir FOLDER] [--agree]`. A ledger made new stays in the first
  shape.
- **Not on a machine the person works at until its disk's owner
  says.** No session runs it on the laptop or the Mac, at any cap,
  before that machine's disk owner has given a cap for it by the sha
  it runs. It is for a ledger a whole shedding leaves over its bound.
- **What changes.** A row of `turns`, `tool_calls`, `inner_calls` and
  `dropped_calls` holds the number of its session's row in `sessions`
  in place of the id. A dropped call's mark stands on its call's row,
  and in a row of its own only where the ledger holds no such call
  under the same session. `served_account` is a number naming a row
  of `accounts`. One index on a turn's session and time stands for
  the two the first shape kept. No row is shed and none is lost.
- **Every old name still reads true.** The rows live in `turn_rows`,
  `tool_call_rows`, `inner_call_rows` and `dropped_rows`, and each old
  name is a view that gives every old column, the session's id and
  the account as their text. So every report, every `.sql` here and
  every query put to the `spend` tool reads as it did, on any harness.
  On a made ledger of 1.27 million rows the reports took between 0.9
  and 1.4 times as long through the views.
- **A harness from before is refused, not misled.** The ledger says
  its shape as its `user_version`: nought as first made, one numbered.
  A session on a harness from before the change holds the ledger open
  and writes the first shape: each such write is refused by a trigger
  with a sentence that says so, the row staying in the session's log,
  where a current harness reads it. It reads true through the old
  names meanwhile. Opening the ledger anew, such a harness fails on
  SQLite's own words, `views may not be indexed`, before it makes
  anything. So run it once the machine's sessions run a harness that
  holds this. A shape number past one is refused by this harness,
  unread and unwritten, with a sentence of its own.
- **A store writes either shape.** It reads the shape before each
  batch, so a session that held the ledger open while it was numbered,
  or taken back, goes on writing.
- **A session with no row gains one.** A row that names a session the
  ledger had no row for gets a bare one, since a number must name a
  row; a count of `sessions` rises by those, and going back keeps
  them.
- **A session's role goes with its row**, into the numbered shape and
  back out of it, where the ledger numbered holds the column.
- **Written anew, as a shedding is**, into `ledger.db.numbered`
  beside the ledger and put in its place by SQLite's backup, under the
  same terms ([`anew.ts`](anew.ts)): the cap on what the drives may
  write, room for three times what the ledger keeps, the keepers'
  lease, the machine's stops and rests. See Shedding What Is Old for
  each.
- **Checked before the ledger changes.** The new file must sum to the
  same cost over the same turns, hold as many tool calls, inner calls
  and dropped marks, and pass `quick_check`; the ledger's tables must
  still be made as they were and the four large ones hold no row more.
  Otherwise the new file is removed and the ledger is as it was.
  `--agree` reads every sum on either side as well and ends 1 where
  one came apart. It ends 3 where the ledger was not changed, 5 where
  it was changed and its log could not be folded in, and 4 where the
  run threw, with what threw; its record then says `failed`, and
  whether the new file was being put in.
- **What the check can't tell.** With the ledger held, the run sees a
  table made otherwise and a row more in a large table. It doesn't
  see a row changed where it lay (a fact filled on a turn, a mark put
  on a call's row) or a row written to a small table after its copy.
  The keepers' lease keeps a current harness's passes off for the
  whole run; a write that goes round the lease in that time can be
  lost. A shedding has the same gap.
- **A run killed** leaves the ledger as it was where it had not yet
  been put in, and `ledger.db.numbered` beside it, which the next run
  removes: remove it by hand where the next run is refused for room.
  Killed after the new file went in, it leaves no record, and the
  ledger's `user_version` says its shape.
- **The way back** is `node scripts/number-ledger.ts --back --cap
  BYTES`: the numbered ledger written anew in the first shape, row for
  row, a turn, a call and an inner call by its rowid, on the same
  terms. It asks room for nine times what the numbered ledger keeps,
  since the first shape is the larger. A run that numbered a ledger
  prints that command. No copy of the old ledger is kept: the disk's
  owner asks for one before a run where it wants one.
- **A shedding reads a numbered ledger's own tables**, and leaves
  what it would leave of the first shape. One thing differs: a
  dropped call's mark goes with its call, however young the mark, and
  a log read whole again gives the mark back as a row of its own.
- **`ledger-numbered.json`** says the last run that began: the shape
  the ledger stands in, whether it was a way back, the rows written
  anew, and what a shedding's record says of its terms. A run refused
  since adds `refused` and keeps the rest; one left to a pass that
  holds the lease writes nothing.

## Other Machines' Sessions

The ledger is read from this machine's session logs, and a session on
another machine writes its log there. On 3 December 2026 this machine
held no turn of any of the 394 sessions other machines were running or
had run, so a hypha worked mostly elsewhere read as costing a fraction
of what it did.

Each session says its day's turns and cost in its presence, which the
node carries to every machine. Every pass, the keeper's or the tool's,
takes those into the ledger's `days_said_elsewhere` table, a row a session
and day: a few numbers, never a log. A report says them apart, under
`On other machines`, cut the way the report is where a presence says
it (hypha, day, model or session) and by machine otherwise. They are
never added to the ledger's total, which is read from logs, and a
query reads them from the `spend_elsewhere` view.

- It is each session's own word, counted as each assistant message of
  its own loop ends. A day is the day on the session's machine, and
  its hypha the one its presence names; one naming none stays an
  unattributed slice. What that machine's run store holds of subagents
  and review rounds isn't in it.
- A figure is as fresh as the last pass that heard it. What a session
  took in its last minutes before its day turned, or before its
  presence was let go, can go unheard.
- Every turn is counted once. A session says its day whole, wherever
  its turns were made, so the turns of that day this machine's logs
  hold are taken off as it is read: one that moved away part way
  through a day keeps what it made elsewhere, and one whose log has
  since come here is counted from the log. A session says when its
  count for the day began (`since`, beside `day`), so the turns taken
  off run from that moment to its last turn: the day's start on its
  own clock, or, for a session carried in with another day's count,
  the moment it was carried in, since what it made before that is in
  the count of the machine it left. A session carried west, onto a
  date it left behind, goes on counting the day it brought until the
  clock there passes it: a second count for the earlier date would
  share that date's row with the first, which keeps the greater. Such
  a day can last fifty hours, and one that says no beginning or no
  last turn is still read as one clock's day at most, so a turn made
  here early or late in it is counted twice. One carried west whose
  presence didn't come with it is counted afresh from its log under
  the earlier date, and the calls it made on the clock ahead since
  this clock's midnight are then in two counts.
- A session of a version before `since` says only the date, and a
  presence names no time zone. Its turns taken off run from as early
  as that day could have begun on any clock, and at most 25 hours
  before its last turn. That errs low: turns made here late on the
  day before come off a day then worked elsewhere, though a turn an
  earlier day of that session already covers comes off that day
  alone. It lasts until that machine runs a version that says
  `since`.
- A session, a machine, a model or a hypha is kept only where it is
  shaped as its name is: a report prints them to a model, and another
  machine's presence is its own word. A session or machine that isn't
  is not heard; a model or hypha that isn't is an unnamed slice.
- A pass that can't hear other machines still reads this machine's
  logs, and says why in its stamp (`unheard`), so the report says it
  whichever session ran the pass. A presence folder that is there and
  can't be read is such a failure; one that isn't there is a machine
  with no mesh. A pass that never listens for them, as the daily
  measure's, or that fails before it could, leaves what the stamp
  before it said, so the report goes on saying it until a pass hears
  them.
- It is the one thing in the ledger no log here can give again. A
  ledger made afresh hears each session's latest day and nothing
  earlier.

## Beyond a Total: Tool Calls, Drops and Verifiers

The ledger holds three other things past turns and their cost:

- Every tool call, content addressed by its arguments and its result,
  with no bytes of either kept. `cost --repeats` names arguments asked
  more than once inside one session, which the context could already
  answer.
- Which calls a compaction dropped, and which of those were asked again
  afterward. `cost --regret` names that: a dropped answer re-fetched is
  the compaction having been wrong, measured rather than estimated.
- Which calls ran a verifier, classified from the command text at scan
  time before that text is digested away, and how each kind fared.
  `cost --verify` reports pass rates worst first.

## Asking the Ledger Directly

The named reports answer the questions that recur. Anything else is
one SQL `SELECT` passed as `cost --query`, over views the ledger
defines for itself:

- `turn_facts`: one row per billed turn, with its cost split by
  channel, the context it ran at, what came before it on its branch
  (a compaction, a model change, a tool change, a typed message,
  results), the gap since the turn before, an estimate of what was new,
  and the run it belongs to.
- `misses`: the turns whose cache write ran past what was new, with
  the excess and its likeliest cause.
- `cycles`: the stretch from one compaction to the next, per session.
- `runs`: everything one typed message set going, counted once however
  many forks copied it.
- `compaction_moments`: how each summary was written, whether a
  request was stopped for it, whether the run resumed and how quickly.

A role is not a column of these: join `sessions` on `session_id` and
read its `role`, the empty string for a session started under none
and null where no log was read for it. A turn stamped at or after its
session's `moved_at` is booked to `moved_role` instead.

The query runs on a read-only connection, so it cannot change the
ledger whatever it says. An answer past 5,000 rows is refused rather
than cut, since a cut answer reads as a whole one; aggregate it or add
a `LIMIT`. The first 40 rows are shown and the rest are stored behind a
handle. The views are recreated each time the ledger opens, so their
definitions always match the code reading them.

One ask comes from the harness itself and not from a session: at a
landing, a session's own reading asks what its hypha spent in seven
days (`quest-spent.ts`, over `lib/internal/session/quest-spent.ts`).
It is answered from that read-only connection alone, as the sum of
the hypha's turns in this machine's logs and of what sessions on
other machines said they took, so a landing opens no store and
indexes nothing. A ledger that is missing, or was made before these
views, answers nothing, and the reading goes without the figure.

A second is asked as a run ends (`bar.ts`), at most once in half an
hour for a quest: what the session's quest spent in seven days, set
against what it merged in them that a machine the person works at
holds (`lib/mesh/looks/undelivered.ts`). Joel, 16 December: «every
time i try we make tiny progress and then burn tokens on not
delivering anything». A quest at or past a bar, 100 dollars and each
double of it, with nothing live is said one line
(`lib/mesh/past-the-bar.ts`): «QUEST has spent $150.00 in seven
days, and by this machine's record it merged nothing in them.», or
the changes it merged with the machine each is not on. The line is
kept for the quest, so each of its sessions on the machine hears it
once as its next run starts, as a standing context (`lib/prompt`),
and the session that crossed the bar says it on pi's bus, where its
peer tells the quest's own group and nobody wider. It is a reading
and asks nothing: what a cell does about its row is the cell's to
decide. It is taken back once something the quest merged is on a
machine of theirs or its spend falls under the first bar, and the
next line waits for a higher bar. A quest whose merges can't be
placed (a repository no machine of theirs is built from, a node that
doesn't answer) is told nothing rather than that none is live.

For the week from 2026-09-24, these views gave the same turns, spend,
compactions and aborted requests as the scripts they replaced, and
misses within three percent.

## Retrospection Without a Second Store

The ledger is a plain SQLite file of TEXT and INTEGER columns, nothing
exotic. DuckDB reads it directly through its own `sqlite_scanner`
extension, with no export step and no second copy of the data to keep in
step with the first:

```sql
INSTALL sqlite; LOAD sqlite;
ATTACH '~/.local/state/pi/agentic-harness.pi/observability/ledger.db'
  AS ledger (TYPE sqlite);
SELECT * FROM ledger.tool_calls LIMIT 10;
```

DuckDB does not see the views, since it reads the tables beneath them.
`cost --query` is the way to use those.

This is the retrospective leg the plan called a Parquet and DuckDB
derivative. A Parquet export was tried first and dropped: the only pure
JavaScript writer available through this project's registry ships no
TypeScript types and shows no sign of active maintenance, a poor trade
for a second materialisation of data a SQL-speaking tool can already
read where it sits. DuckDB's own SQLite reader costs no code and no
dependency, and it is DuckDB doing the retrospecting either way.

## Files

- `index.ts`: registration, store lifecycle and the `spend` tool.
- `indexer.ts`: walking pi's session directories incrementally;
  `carried.ts` keeps where each pass stopped in a log, over
  `lib/ledger/carry.ts`, which writes a scan's state as JSON.
- `roles.ts`: the role each session was started under, read from the
  head of its log once a pass has read the logs, and the role one was
  moved up to, read on from where the pass before stopped.
- `report.ts`: pure formatting, tested without loading pi.
- `grouping.ts`: what the tool groups by and the word each is said
  by: the ledger keeps a hypha under `quest`, the tool's `by` says
  hypha, and a call that says the older word groups the same.
- `quest-spent.ts`: what one hypha spent since a time, answered to a
  session's own reading; `quest-spent-here.sql` and
  `quest-spent-elsewhere.sql` are its two statements.
- `bar.ts`: a session told once when its quest is past a bar with
  nothing live, read as each run ends.
- `elsewhere.ts`: what other machines' sessions took, read from their
  presences at each pass, over the ledger's own `elsewhere.ts`.
- `budget.ts`: which budget the session spends, the footer's mark for
  it and `/budget`'s report, all pure; `budget-item.ts` keeps the item
  current and registers `/budget`, over
  `lib/internal/spend/spend-watch-budgets.ts` and
  `lib/internal/spend/claude-plan.ts`.
- `shed.ts`: one run of the ledger's shedding and its record, and
  the night's run with what it holds before it begins;
  `shed-stops.ts`: what pauses it on its machine; `shed-said.ts`:
  what a report says of it.
- `number.ts`: one run of the change of the ledger's shape, its
  sessions as numbers, and its record.
- `anew.ts`: the terms both are held to, since each writes the
  ledger anew: the cap, the room, the lease, the stops and rests,
  and what putting the new file in is weighed at.
- `bound.ts`: what the keeper's pass does to keep the ledger's folder
  within a bound; `shrink.ts` decides when the ledger's file is
  rewritten without its free pages and says what that did, over the
  ledger's own `shrink.ts`.
- `disk.ts`: the disk report, over `lib/internal/quest/workspace/footprint.ts`,
  which measures and decides what could go.
- `resources.ts`: the per-turn resource figures and their report, over
  `lib/internal/spend/resources.ts`, which reads the kernel's counters.
- `missions.ts`: the missions' rows and how they read, pure;
  `missions-input.ts` gathers them from the ledger (the three
  `missions-*.sql`), the record of what each hypha proposed and what
  the machines are built from, over `lib/mesh/looks/reach.ts`, and
  over `lib/internal/spend/missions-under.ts`, which says the hypha
  each row is under and what the rows beneath a lead's came to.

The store, the turn and session types live in `agentic-harness.core`'s
`observability` module, since a billable turn is not a pi-specific idea.
Reading pi's log format is: the scan, the tool-call and dropped-call
classification, and `repoOf` all live here, in
`agentic-harness.pi/lib/ledger/`, moved out of the portable package once
the layering error was noticed.
