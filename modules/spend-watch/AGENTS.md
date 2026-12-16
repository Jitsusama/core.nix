# spend-watch

A Rust daemon that keeps the account told what its AI use costs. It reads
pi's session logs as they grow, its agents' as well (a swarm's, a review
council's), the harness's subagent runs and its quests, and the feeds a
machine names for a provider's bill; keeps every dollar by
hour in `history.db`; and writes `status.json` and `collection.json` for the
shell, the overview's row, the margin and the collection on Super+U, and
`budgets.json` for pi's footer, a budget's drawer in the launcher and the
budget a session's drawer names. Every fact in it is in words too, each
budget's and allowance's `said`, so neither pi nor the shell formats one. A
cap's row in `collection.json` names its window there, so both open one
drawer, and a period's row carries its own drawer's facts, `drawn`. Its
socket tells the shell the same collection and budgets as records, the
shell's daemon interface (`src/interface.rs`): a session's figures, a
quest's, a row, a report and its words, a budget and the budget a session
drew on each one record, and after each pass only those that changed, so
the shell remakes only what a pass moved and watches each kind only while
it draws it. The launcher's rows are told ready too (`src/ready.rs`), in
the form every daemon serves its rows in (`../ready-rows`): each worded
from the launcher's words.json, which the config names as `vocabulary`,
and spaced, so the launcher only places and draws them. A watch naming a
`place` hears only that place's rows and summary, so the shown list's
reader and the quiet one's each hold their own. The socket takes
the shell's acts too (`src/acts.rs`): `run` does what a row offers, going
to a session or starting its sign-in through niri, and `expect` marks its
finding expected, each named by the row's key so the socket runs only what
a pass put in a row. The bar's piece acts the same way, naming an action
of `status.json` by its `key`. A report's row carries no copy of its own:
its words change with each of its figures, so carrying them re-sent the
row each pass, and the launcher asks `copy` with the report's id at
Return instead, answered from what's held. The files stay for pi, the command line and
the checks, and for the shell while the socket isn't there. A check or a
VM test standing in for the daemon writes those files and runs
`spend-watch serve`, which tells them on the socket as a pass would,
answers a report's copy, and refuses every act as not answering.
[`home.nix`][1] renders its config and runs it; the [contract][2] says what a
feed speaks.

## How It Decides

- **Figures.** Each hour's dollars come from the best source that has it: a
  feed's warehouse once it settles the hour, its live meter, pi's logs times
  each model's learned ratio of bill to list ("about"), and pi's logs at list
  prices where nothing has ever billed. Every source degrades on its own, so
  being cut off, signed out or offline leaves pi's logs, which always read.
  `src/series.rs` holds the order.
- **Tracing.** Every piece of spend carries its session, quest, repo, model,
  tool, agent kind and budget, so every cut is a sum of the same pieces and
  every report agrees with every other. A quest's spend rolls up to its root,
  and for the launcher's Agents to every quest above it, today's each a
  family in `collection.json` (its whole, its own and its subquests'), so
  an orchestrator says its orchestration's without the shell adding. Each
  session that spent this month, or in the last seven days where those
  reach into the month before, has `sessionsOver` there too:
  its last hour, today, this week and this month, each as dollars, whether
  estimated, and the two said, for Agents to cut by session, network and
  machine. Beside it `sessionsOverNames` says how far back it names,
  `month`. It speaks only of sessions whose logs this watch's history
  holds, and of the pass that wrote it: a reader that finds the key
  saying `month`, under a heartbeat in `status.json` that is of now,
  may take a session `sessionsOver` doesn't name as having spent
  nothing this month only where that session's logs are ones this
  watch reads. A session on a machine whose logs aren't brought here,
  one a bill names that no log here knows (counted as `elsewhere`),
  one whose log didn't read and one begun since the last pass go
  unnamed and may have spent. Any other value, as no key, tells a
  reader no more than the spans do. A file without the key says
  nothing of how far back it names: an older watch's, or a watch on
  hold's, which read nothing. `machinesRead` names the machines whose
  logs this watch reads, by the config's names: this machine's (its
  `machine`, or else its host name), then each brought here. A name
  there says where the watch looks and not that it read: a brought
  folder that is empty or stale is named all the same, and the names
  are the config's, which a reader must hold against its own name for
  a session's machine. A watch on hold, and an older one, leave the
  key out. The status's `logsReadAt` says when the last read of the
  logs began that passed over none, as an RFC 3339 instant by the
  wall's clock, read before the walk it stamps (`read_stamped`,
  `src/daemon.rs`):
  a session begun before it on the watch's own machine, that
  `sessionsOver` leaves unnamed, had spent nothing by then this
  month, where `sessionsOverNames` says `month`. It vouches for no
  session of a brought machine: a brought folder that is empty or
  stale reads whole all the same. A read that passes over a log
  leaves the last whole read's instant standing, so it can be old
  and a reader weighs it against its own clock; an instant kept that
  is later than a read's own clock, as after the clock is set back,
  is let go by that read. A log made in a settled folder that held
  none, which no watch follows, waits for the walk of every folder,
  up to six hours (`SWEEP`, `src/ingest.rs`), and the instant vouches
  for no session begun there since. A folder the walk can't list, a
  folder's entry it can't read and a log it can't look at, wherever
  it looks, are each passed over and counted, so such a read is not
  whole; only where nothing is there, or what is there is no folder,
  is there nothing to count, or a link's own text leads out of its
  pattern's root. One passed over is journalled once while it stands
  so and after each sweep, and its run never settles, so every read
  counts it. A read that can't list this machine's own sessions is no
  read, though every other log is read. The instant is at the
  status's top, and beside it `logsUnread`, how many logs and folders the last read
  passed over, left out where no read has ended or the last couldn't
  list this machine's own sessions: the status is written every pass
  and its beats carry both. The collection says neither: a stamp there
  had it written again at every whole pass, the idle ones too, and its
  reader takes the status's since 16 December. The key is left out
  until a read has been whole, by a watch on hold and by an older
  watch.
  `questsOver` holds the same four spans for each quest that spent
  this month, or in the last seven days, by its whole id: the sum of
  what each session spent while on that quest, with the runs it
  started then, whatever the sessions' ids and across every machine
  `machinesRead` names. On 16 December nothing reads it yet: it is
  there so a reader can take a cell's spend by its quest, since a
  cell outlives its sessions and by its newest session's id reads
  that session's alone. It is the quest's own spend and none of a
  quest under it. The id is a log's word, held against no quest's
  record. A turn is on the quest its log last named, and until it
  names one on the quest whose workspace it began in, or on none. A
  run's agent whose own log names a quest is on that one. One whose
  log names none, what of the run's cost no log covers, and a
  session's bill in an hour it has no turn in are on the quest their
  session spent most on in the last hour it spent in, at or before
  theirs: spend is kept by the clock hour, so a session that changed
  quests inside the hour it started a run in can have the run on the
  one it had left. Only named quests are weighed there, each by the
  whole it spent that hour, so the hour answers none only where the
  session named none in it, and then none stands though an earlier
  hour named one. A run with no recorded starter is on none. A run's
  agent billed in an hour it has no turn in is on the quest its own
  log named in its last hour spent, else its run's. Spend on no
  quest, or an empty id, is no quest's, so the quests' sum can be
  under the sessions', or over, by a run no
  session is recorded as starting whose agent's log names a quest.
  `questsOverNames` says `month`: each quest that spent a cent this
  month in a log this watch reads is named. It vouches for less than
  `sessionsOverNames` does, since a quest is many sessions. A quest
  left out is not thereby one that spent nothing, and a named one's
  figure is whole only where each session that served it this month
  is one whose log this watch reads, which the file doesn't say: a
  reader holds a cell's sessions to the session's rule before it
  says a quest's figure as the cell's whole. A watch on hold holds
  `questsOver` empty and leaves the names' key out.
  Spend is
  kept by the clock hour, so the last hour is this
  hour's whole and the part of the hour before that sixty minutes reach
  into, as though that hour were spent evenly, and is said as about. It
  is no part of today: just after midnight it reaches into yesterday,
  and can be more than today. A
  row of a period cut by session, machine or repository says the one it
  is a row of, as `session` (its whole id), `machine` (the name the watch
  knows it by) or `repository` (as the watch names one from where a
  session ran), kept on its line and served in the row's `held`, for the
  rebuilt Agents to open the thing from its row. The agents daemon reads
  `sessionsOver` for a cell's spend; on 14 December nothing reads a
  row's `held` yet. A session's id begins with its time,
  so sessions begun in the same minute or so are alike in the first
  eight characters a row names one by: where two would share a row, each
  is named by its id's last four too and has its own. A row two sessions
  still share, spend no log here knows, another tool's bill, work in no
  repository and work in a directory that's no checkout and no tree,
  which is named by the directory, say none.
  A bill that doesn't say which session spent it is shared by its budget's
  pieces on its model, by their list prices, since models are priced
  apart; a metered hour keeps what other tools spent on each model as
  theirs on it.
  When pi carries a session into a new log it copies the old entries ahead
  of the new header, so what comes before the header is the parent log's
  to count, unless that log is gone.
- **Agents.** The config names where agents' logs are kept, by patterns
  whose each `*` is one name, so a large tree beside them is never walked,
  and the kind of work each pattern's are. A run's agents (a council's
  reviewers, a judge) are that run's work, under the session that started
  it and in its quest, at the hours their logs have turns in, and the
  run's own total counts only what no log of it covers, as a fleet's,
  which keeps none. Any other agent is its kind's, named by its session's
  name, and serves the quest whose workspace it works in until a quest
  entry says otherwise. A folder at a pattern's first `*` (a council's run,
  a quest's workspace) that has gone a day unwritten, its logs read to
  their end, is walked no more, though its logs are still read each pass.
  It's walked again when a folder the walk read in it changes (a reviewer
  asked again makes one), when the watch hears a write under it, and at
  least every six hours, which finds a log made in a folder that held none.
  One whose log folder the watch can't follow, as when the account's
  inotify watches are spent, is walked each pass, said once in the journal.
  `src/ingest.rs` finds them; `src/series.rs` maps them.
- **Machines.** Another machine is counted as this one is, the only
  difference being where its credentials live: the config names where its
  session logs and its agents' logs are brought, and each is read the
  same way, so its budgets come from its own logs' entries. Each session
  is its machine's, kept on the session rather than each turn, since a
  run's agents run where their session does; a session read before
  machines were is this machine's. The by-machine cut shows each machine
  by its name, this one by the config's `machine` or else its host name,
  pi spend no log explains as elsewhere, and another tool's bill as its
  tool's, since a bill names no machine. It shows only for a period in
  which another machine spent money, not just took turns on a plan. Only
  another machine's logs are read: its subagent runs and quest
  workspaces stay there, so its runs' spend beyond their logs is
  elsewhere. A copy's turns from before its header are its parent's when
  the parent's log is beside it or any of the parent's turns from before
  the fork are held already, read from any machine's logs, so every copy of a
  session agrees, and a parent the history knows only by its header takes
  nothing; a copy brought before its parent counts whole until the parent
  lands, then is read again for its own turns. A brought log drops what a session of
  this machine's was counted for only when its header begins when this
  machine's log of it does. Each machine's sessions folder
  stands apart from every other's where it really is, links passed over
  inside, so nothing is counted twice. A session copied to another
  machine and gone on there keeps its id, so its logs share the turns
  from before the copy: each turn is kept once by its session, time,
  model, kind and tokens, and each refusal and unresolved budget by its
  session, time and model or budget, whichever log said it first. A
  session once read from a log here stays this machine's, as this
  machine says it; one only elsewhere is the machine's whose log was
  last read from its start, so a machine renamed, or its logs brought
  somewhere new, takes its sessions along. A log replaced or shrunk is
  read again from its start. When it's its session's only log, what it
  no longer says is no longer counted; when it's one of several, gone
  from disk or not, its session's turns stay, since which log said what
  isn't kept, and clearing old logs away never lowers what was counted. A finding
  on another machine's session offers no terminal to go to. The logs
  are read as they grow in place, which whatever brings them has to
  keep to: a log replaced on each copy is read again whole every time,
  and a session two other machines both carry on then takes the machine
  of whichever log was read last.
  A brought folder is trusted as fully as
  this machine's own: its refusals, budgets and workspaces count here,
  and its headers can drop what another brought machine's logs were
  counted for; only this machine's counts are guarded. A copy cleared
  away while it still waits on its parent keeps the parent's turns. A
  fork whose header names as its parent a snapshot taken for it
  (`.fork-` and its own id, a file gone once the fork was made) names
  no session to wait on, so the history is asked instead
  (`src/twins.rs`): where one of the newest 32 turns it copied is held
  under another session too, as that session's own, the log the
  snapshot was taken of was read here, and the fork counts its own
  turns alone. So it does where its newest copy is, to the instant,
  the latest turn another session let go: a fork of a session left
  longer than turns are kept finds no twin, and the hours keep what
  that turn cost. That it did is kept by the session, so a log of it read
  again, or brought back from another machine, counts none of them
  once its twins are let go. Until a twin is held the fork waits,
  counted for what it copied, and gives it back when the log it was
  taken of is read. One that copied nothing the history holds, taken
  before its source's first turn, can have no twin: once it holds a
  turn of its own it waits on nothing. A history that can't be asked
  is said for that log, which is read again next pass, and never taken
  as no twin. No folder is asked of: one made later, cleared away or
  moved changes nothing. Only the path the snapshot is named by is
  looked at while a fork waits, where no file ever is. A twin another
  fork copied proves
  nothing, so a fork carried in and a fork of it, carried in too, count
  each turn once between them.
  Known wrong: a fork whose every twin of those 32 was let go, and
  whose newest copy is older than the latest turn its source let go,
  waits for good, counted beside the hours that keep what its twins
  cost: one first read more days after it was made than turns are
  kept, its source having gone on meanwhile, or one taken of a session
  whose turns went before cut-offs were kept by session. One twin
  drops all a fork copied, though the log it was taken of may be part
  read or cut short; a twin under a session whose start
  isn't kept proves nothing; and a brought header's time is trusted
  for the ask, as a brought log is for the turns it holds: one written
  to hold another session's turn as its own would drop what that
  session's fork copied. A log read under the rule before this one, which asked
  whether the snapshot's folder was on this machine, is settled by
  that rule once more and by the history from then on.
- **Budgets.** pi's logs name one provider for everything a proxy
  carries, whether it spends Joel's own key or a team's token, so each
  turn's budget is worked out: the budget claiming its provider, since
  that's what's paid (pi-claude's `claude-code` is the Claude plan's);
  else the one the nearest budget entry among its ancestors names, which
  the harness writes as a session's budget changes; else the default. A
  run's agent whose log names none draws on what its session did at that
  hour, the default where none started its run. A name nobody declared
  counts as itself, shown as undeclared, so
  the budgets always sum to the whole. A feed's bill and caps are its
  budget's unless a record names another; a budget no feed bills is
  estimated from the logs; a plan's turns cost nothing but its price,
  their list prices kept as what they were worth. Each allowance
  counts only its budget's spend, and so do its outlook, its warnings and
  the tokens warning. A share of a window is never turned into dollars,
  so the whole across budgets is billed dollars only: metered spend and
  each plan's price over the days it covers. A share's own forecast is
  its climb: `budgets.json` says beside a plan's window when it runs out
  (`runsOut`: `at`, `level` as the tokens warning's, and `said`), at the
  rate what's used rose over the last fifth of the window, an hour at the
  least, and only where that comes before the window resets. A window
  read once since it began, one not rising, one last read over two and a
  half hours ago and one that says no reset say none; one its feed says
  is refusing ran out when it was read so. `src/budgets.rs` attributes,
  `src/standing.rs` says how each stands, `src/share_out.rs` when a
  share runs out.
- **Rent.** The machines rented for the work cost money no model's bill
  holds. Where the config names one (`rent`: `samples`, `named`, `shapes`,
  `disks`), each pass takes in what a file of samples of the cloud's own
  list has gained, a JSON line a sample, written by whoever may ask the
  cloud; the watch asks no cloud itself. Each span between two samples is
  priced by the config's table: a running machine by its shape, a disk by
  its kind and size whether its machine runs or not. Each thing pays
  half the span as the one sample lists it and half as the other does:
  one both list counts the whole span and one only one of them lists
  half of it, a machine's running and its disks and the loose disks
  alike, so a disk that moves between a machine and the loose list, as
  one left loose by a machine deleted, pays once. The spans
  are kept as each clock hour's sum for each machine, in dollars at the
  table of that pass, so the file may be cut short behind the watch and
  a rate corrected later doesn't reach hours already kept; hours over
  sixty-two days old go. `collection.json` says `rent` from them: an
  hour now, today, this month, the last twenty hours, and each listed
  machine's own with who asked for it where its name says. A machine
  whose rate is short of something the table has no rate for, the
  shape it runs on or a kind of disk it holds, says so in its row by
  `unpriced: true`, a key left out of a row the table prices whole,
  so a reader that sums the rows can withhold the sum. `rent` says
  `unpriced` at its top too, `true` wherever the last sample holds
  anything the table has no rate for, a loose disk's kind too, since
  its own `rate`, `loose` and `said.rate` are then short, and `false`
  where it holds nothing such, and no disk dropped for its size, or
  no sample speaks of now. Both speak
  of the last sample and this pass's table, not of the hours already
  kept. The top key is left out of rent unread alone, so rent that
  is read and holds no top key was written by a build from before
  it: a row's key left out then proves nothing, and the notes' «The
  table has no rate for» line alone says a rate short.
  A row's key left out says its rate whole only beside a top key
  that is there. A disk of no GB takes nothing from a rate whatever
  the table holds, so it marks nothing and its kind is named in no
  note. A 0 is the cloud's own word, not a size gone unread: the
  sampler writes each size as the cloud's list says it, and one it
  can't read costs that minute's whole sample, never a 0 (its
  keeper's word of 15 December). A disk listed at a size below
  nothing, over a million GB or no number is a line gone wrong: the
  price drops it over a disk somebody pays for, so it marks its row
  and the top whatever its kind, and a note counts such disks and
  names after «held by» what holds them, each once: a machine by its
  name, one with none as «a machine with no name», and a loose disk
  as loose, the first eight and how many more hold one. The
  row, the top and the notes are said by one answer
  (`Renting::short`, of a machine `short_of`), so none says a rate
  whole that another says short. The keys speak of the table and of
  sizes alone: a machine in a state other than running pays nothing
  for its shape and marks nothing. No bill is
  read, so every figure is about; nothing reaches back before the first
  sample; today and the month begin at the UTC clock hour that holds
  local midnight; two samples over an hour apart count nothing between
  them. `uncounted` says how many whole minutes of `today` and of
  `month`, each from its start, lie in no span counted: before the
  first sample, between two over an hour apart, and, once the last
  sample is over an hour old, from it up to now, since a span over an
  hour counts nothing whatever sample comes after. Each clock hour is
  asked alone and counts no more seconds than it has, from the start
  of the hour the span's figure begins in: an hour whose spans were
  counted twice, as after the samples file is read again from its
  start or a clock is put back, pays for no other hour's gap, though
  within itself it can still hide one; the notes count such hours
  («Hours kept that hold more seconds than an hour has»). While the last
  sample is within the hour the count stops at it, and the minutes
  since are the next sample's to count. It is written as noughts
  where every minute was counted, and left out where no last sample
  is kept, where the one kept is stamped ahead of the clock, and of
  rent unread. So a figure is whole where its key is there and
  nought, and short where the key is over nought or left out; a day
  under half a minute old rounds to nought. `said.today` and
  `said.month` end in `+`, a floor, wherever the key says short or no
  sample within the hour speaks of now, so a reader that shows them
  shows a figure that says it is short; `today` and `month`
  themselves, and each machine's, stay what was counted, for a
  reader to mark by the key. `notes` say that, up to the last
  listing or up to now as the key counts, with what the
  table doesn't price, a file
  that isn't there, samples that weren't taken in and why, and the
  lines that didn't read: one that's no sample, one stamped over five
  minutes ahead of the clock, and one longer than the eight megabytes
  a pass takes, each passed over and counted as the file stands, so
  the count goes with a file emptied or gone. The history keeps that
  count under the key `rent_unread`: a count of lines, and no mark of
  rent unread. Only a plain file is
  read: the path is opened without waiting and what was opened is
  asked what it is, since a pipe there would wait for its writer and
  stop the watch; a terminal there isn't made the watch's own. The five
  minutes are held against the clock as a pass
  begins, so a pass whose clock is wrong loses the samples it reads
  then, and deletes the hours its clock calls old. A last sample kept
  ahead of the clock is let go where the reading goes on from where it
  stopped; where the file is read from its start it stands, as the one
  mark of what was counted, through every pass that reading takes, to
  the length the file had as it began and no further: it is let go for
  the first line that ends past that length, so a file read again
  counts nothing twice however long it is and what it gains after is
  read as any other. A file found shorter than the length kept, as one
  cut at its tail while it was read again, is held to the length it
  has. A file met
  part-written and grown since reads as one that gained samples, so
  under a clock gone back what it grew by is counted again; so too one
  met short part-way through such a reading, as one written again in
  place or cut at its tail, that grows back to what it held. One cut
  and grown past the kept length between two passes is held to the old
  length, and what it gained inside that is passed over. A kept last
  sample that doesn't read is no mark, so what a file read from its
  start under it still holds is counted again; the watch makes none
  such, and the notes say one. A clock
  gone back and a sample once stamped ahead can't be told apart, and
  either way the error is the size of the clock's fault; while the last
  sample is ahead of the clock the notes say its stamp and what the
  clock read at the pass that first met it so, both to the second and
  in UTC. That reading is kept with the sample's stamp until no sample
  is ahead, is said only of the sample it was kept for (by its stamp
  to the second, and only where it reads as a time that sample was
  over five minutes ahead of), and no pass's own clock is said: the
  collection is written only when its text
  differs, so a note that moved with the clock had it written again
  every pass. Rent then holds still from pass to pass; where hours
  are kept its last twenty still move on as each clock hour turns.
  Machines of one name are one in `rent`, their rates summed. Where
  the config rents, the daemon's pass and its hold write `rent`: hours
  that can't be summed that pass, and a watch on hold while a newer
  one keeps the history, say it unread. `unread: true` is the mark,
  left out where rent is read: with it every figure is nothing known,
  `hours` is empty, no sample is seen and `notes` says why, where
  rent before a first sample has the same empty `seen` and null `rate`
  over zeros that are counted. A reader must take empty `hours` as
  rent unread too, whatever the mark says: rent that is read always
  says twenty hours, and a watch built after unread rent was first
  written and before the mark writes unread rent without the mark.
  The reader in this repository, the agents daemon's
  (`modules/agents/src/rent.rs`), holds both: it says rent unread
  where the mark is set or no hour is said. No `rent` at all is an account
  that rents nothing, with five exceptions: a watch built before
  unread rent was written at all writes none on hold, which nothing
  in that build's collection tells from a hold over a config that
  rents nothing, so a reader can't know which: the agents daemon's
  says rent unread under a hold that says no `rents` and writes no
  rent, and takes one that says `rents` false as renting nothing;
  that build writes none
  either on a pass whose hours can't be summed, which no row tells
  and only its journal says; until a pass or a hold's
  turn of this run has written, the last run's `rent` or lack of it
  stands, as it does after a pass that fails before it sums; a hold
  over a config from before the account rented says `rents` false
  and writes none, which a reader takes as renting nothing all the
  same, as the agents daemon's does, for as long as the hold lasts,
  since nothing in that collection says more, though cadence's
  measure of the machines' list
  (`modules/cadence/src/hour/measures/listed.rs`) doesn't: it takes
  «rents nothing» from a pass alone, under a heartbeat of now, and
  leaves itself unjudged under any hold or a stopped watch, since
  unmade it would tell a miss fixed for good; and
  `show collection` says none. A watch on hold says so by a key of
  its own, `hold: true`, left out of a pass's collection, so a
  reader needn't tell a hold by how its row is worded; and with it
  `rents`, true where the config rents, when `rent` is there and
  unread, and false where it names no rent, when `rent` is left out.
  No `hold` is no proof of a pass: a build from before the key holds
  with the row keyed `held` alone, and the builds that hold are
  mostly older ones, booted over a newer history. So a reader tells
  a hold by `hold` or by a finding keyed `held`, either one, until no
  build without the key can be booted; the two examples hold that
  row's key. A hold that says no `rents` is such an older build's;
  this build's maker sets `hold`, `rents` and `rent` as one. `rents`
  is the held watch's own config speaking, which may be older than
  the account's renting: false says that config names no rent, not
  that the account rents nothing, the exception above of a hold
  over a config from before the account rented, which a reader
  can't tell. `hold` and `rents` stand as `rent`
  does until this run's first pass that works has written, through a
  hold since ended and through passes that fail; the status's row
  `held` under a fresh heartbeat says the hold is still on. The two
  examples
  under `contract/collection` hold what a hold's turn writes, whole
  but for the history's shape in its words, for a reader's cases to
  read; a case here fails when the turn writes otherwise. The
  collection bears no stamp of its pass, since it is written only
  when its text differs: a reader's first handle on rent gone
  stale is the status's heartbeat, which goes on for eleven minutes
  past the last pass that worked. Those are minutes awake, counted by
  a clock that stands still while the machine sleeps, where the
  heartbeat is stamped by the wall clock; and a reader adds its own
  allowance of silence, the shell's being two minutes. So rent may
  stand longer than eleven minutes unrenewed under a heartbeat that
  reads current. The second handle is `rent.seen`, the stamp of the
  last sample taken in, read against the reader's own clock: it stops
  moving when the watch stops passing and when the samples stop
  coming. A stamp up to five minutes ahead of the reader's clock is
  current, that being the watch's own allowance for a clock, and one
  over an hour old is stale. One further ahead than five minutes is
  no handle: the watch writes none such by its own clock, so a reader
  meets one only where its clock and the watch's differ, as after a
  pass under a clock since put right. Past the hour a watch still
  passing says no `rate` for the account, yet goes on saying each
  machine as that last sample had it, its own `rate` and whether it
  is `running`, and `loose` with them; so of a machine the stamp is
  the one handle, where the account has its null `rate` and the note
  of when the machines were last listed too. An empty `seen` is no
  handle at all: rent that can't be dated, never rent that is fresh.
  It is empty in five states, which the notes tell apart: before a
  first sample; under rent unread; while the last sample kept is
  ahead of the clock; where the last sample kept doesn't read; and
  where none is kept though hours counted are. No pass of this watch
  leaves the last two: a history written by other hands, or by a
  build whose sample is shaped otherwise, does. In the last three
  `today`, `month` and the twenty `hours` still say the hours kept,
  under a heartbeat that reads current, and `rate` is null.
  Rent joins no budget, cap, forecast or finding. The agents
  daemon reads `rent` from the collection for a machine's page, and
  reads the second handle alone: it holds `rent.seen` against its own
  clock, by the same five minutes ahead and hour behind, and says no
  figure of rent marked unread or stamped outside them. It reads the
  first handle too (`modules/agents/src/spend_beat.rs`): once no
  status with another heartbeat has landed for two minutes of the
  machine's running time it holds the whole collection back, and its
  pages say rent unread over the last notes, so the hour on that
  stamp governs only under a watch that still runs.
  `src/rent.rs` prices a span,
  `src/rent_kept.rs` reads the file and keeps the hours, and
  `src/rent_kept/place.rs` keeps where the reading stopped and what
  the file is known by; `src/rent_kept/rows.rs` makes each machine's
  row and `src/rent_kept/notes.rs` the notes beside the figures. A
  file not known is read again from its
  start, and what keeps it from counting twice is the last sample
  counted, which every sample no later than is passed over: under no
  last sample that reads, one kept that is no sample or none kept
  though hours are, what was counted before is counted again. The
  pass that forgets where a reading stopped says so in the journal,
  with what of the last sample stands: of a file begun again, of one
  emptied and of one gone. It says it once the forgetting is kept:
  while the history can't be written the place stays kept, and each
  pass says the line again above its own failing. That line claims
  no count, whatever became of the file: the pass that says it may
  take nothing, as of a file emptied, gone or holding no whole line
  yet, so a second count is said as what comes if the file read from
  its start holds what was counted, and under a last sample stamped
  ahead of the clock, as what a reading from the file's start passes
  over: every line the file has held whole since that reading began,
  which a file met shorter part-way lessens, while the stamp stays
  ahead, and every sample at or before it once it no longer is. The
  count itself is said by the pass that makes it: the one that takes
  a first sample with no last sample in hand, where none is kept
  that reads or where one stamped ahead was let go for a line past
  the length the file had as its reading began. It says how many
  bytes in it took that sample and that the span up to it isn't
  counted, once, as it takes it, and again only while the history
  can't be written; a pass that takes no sample says nothing of a
  count. What it says comes after turns on where the sample lies,
  which the byte alone doesn't tell, since a reading from the start
  goes on over passes. Within the bytes the file has held since that
  reading began, which the line numbers, any span after it that was
  counted before is counted again. That length is the least the
  file was met holding since: a pass that meets it shorter inside
  such a reading lowers it and says so, from what it was last held
  to (`is met holding`), with what comes of it by what of the last
  sample stands: under one that stands no sample at or before it is
  counted again, so the line asks nothing of its reader; under one
  stamped ahead the stamp is let go for the first line that ends
  past the lowered length; under none kept that reads a span
  counted before is counted again if the file holds it past where
  its reading stopped; and where nothing was ever counted none is
  counted again. The lowered length is kept before the line
  is said, so a pass that can't keep it says nothing and fails, and
  a watch stopped between the two says it never. Past it, as at a clock put
  right over a file only added to, the line says what follows was
  written since, and that it is counted again only if the writer
  wrote again what was counted before, which the watch can't know:
  a file written anew with what it held and met whole at a line's
  end, or one cut and grown again inside the reading, is said so
  while a span is counted twice. What tells such a past line from a
  healthy one is a line of that file before it in the journal: its
  place forgotten (`is read again from its start`, `is empty`, `is
  gone`) or the file met short (`is met holding`). No line says how
  far back to look: the last sample counted is kept without a word,
  and under none that reads there is none, so the only bound is the
  history's own beginning. The watch's start is no
  bound: the place and the length are kept in the history and stand
  through a restart, so the line may lie before one. With none
  before it in a journal that reaches back to that beginning, as at
  a clock put right, nothing was counted twice, unless a watch was
  stopped between keeping a lowered length and saying it, which no
  line shows; a journal that doesn't reach that far, as
  one read from the last boot or one trimmed since, proves
  nothing. No command sums the
  samples, and the file may have been cut since. A span counted
  twice stands in the month until the month turns: nothing takes
  it out, and the hours go only after sixty-two days.
  Where the history keeps no such length, as one a
  build of another shape left, the line can't say which and speaks
  of counting again. Every line of this kind is found by
  `has a sample taken`. Under a stamp ahead the pass that passes a
  file's samples over says nothing in the journal; the notes say it,
  bounded as the journal's line is. Each such line opens `the machines'
  samples file`, where a pass that failed says `taking in the
  machines' samples:` after it, neither holding the other. What of
  the last sample stands only words these lines, so asking it fails
  no pass: hours that can't be asked are taken for kept, and a file
  gone has its place forgotten under them. A file there under such
  hours that holds a whole line to take fails its taking in at each
  pass, as it goes to write the hours, after the line of a first
  sample where it took one; a file that gained no whole line fails
  no taking. The summing that follows fails on such hours either
  way and says why. Nothing is said where the
  place kept was no number and a last sample reads, as only other
  hands leave it, so a quiet journal isn't proof of that history.
  The file's writer only adds lines, so a line of a place forgotten
  is rare.
- **Waste.** Each cache write gets a cause: a compaction, a pause longer
  than the cache lives, a fresh session, a model change. Rebuilt context is
  the money a session spent having again what it had. Some is how an
  account works, so the last seven days' is a finding only past half again
  the median share of the eight weeks before; otherwise it's a report.
- **Forecast.** A mixture of a state-space model on log daily spend and the
  same weekdays of the last eight weeks, weighted by each one's CRPS on the
  last 28 days. Picked by backtest over 175 days against the hour-of-week
  profile, which now only spreads a day across its hours. Its ranges are
  checked against what happened, not recalibrated, since spend changes faster
  than a calibration learns.
- **Caps.** A cap is a clock: simulated paths of the forecast, at its
  budget's share of all spend, give the chance of reaching it before the
  window rolls, and while over, when it comes back. Every change in
  allowance is history, and a cap lowered, lapsed, or a raise about to
  end is an alert. A change is told once it
  has stood ten minutes, or at once when the cap warns or refuses at it,
  and a change back within that time takes both away, since a
  provider's figure can flicker for one reading. A fall stops being an
  alert once the cap is back, and its finding clears at once, as a
  source's health does. `src/caps.rs` `held`. A raise whose end the feed
  can't say, over a fallback already spent, is warned while it stands,
  since the cap refuses the moment it ends and no day can be warned
  ahead of; one the feed could know and gives no end isn't, since it has
  none. The clock's middle path says in which hour the allowance is
  reached at this pace, over the hours its paths cover, said by the
  hour's start so a warning is never late, and the warning
  and the near one carry it with the hour the pace was judged in.
- **Detectors.** Each threshold is set for a stated false-alarm rate. A
  burn is a minute CUSUM against twice a working hour's rate (the median
  hour of eight weeks that spent a dollar) at any time of day, since
  agents left working overnight are work, found past the quantile eight
  weeks of daily maxima crossed once a month. It's the account running
  hot, so it's one note a day, named for the session spending most, and
  never told: the caps say when spending fast is about to cost access.
  Costly sessions are found against their peers with empirical-Bayes
  shrinkage and Benjamini-Hochberg at 5%. Changes of regime come from
  Bayesian online changepoints, confirmed after a week. Something new
  billed in the last day is a note when it's a model or tool, which
  someone chose, and told when it's a credential, which may be a leaked
  key; a day leaning on one model isn't a finding, since a switch to a
  newer one is all it ever said. A price is a
  model's ratio of bill to list moving in a step from one level to
  another: the last three settled days agreeing with each other and all
  outside the month before's tenth to ninetieth percentiles, which lie
  within a quarter of their median, since spend another machine made
  comes and goes by the day; the estimates take the new ratio up at once.
  A budget a feed billed pi for before the day, whose key the warehouse
  billed pi under half what its sessions logged over the last 24 hours
  every feed the config runs has settled, by at least the floor, is
  told: its work went on another key, as two teams' did on 17 and 18
  November when the pi host sent its own key for every conversation.
  Plans and budgets first billed within the day are left out, since
  nothing bills them to disagree; a feed settled more than 48 hours
  behind, or past now, is told once in their place, by name, and a
  feed the config runs that bills pi without saying how far it has
  settled holds every budget back, told as a note under a key of its
  own, after any wrong row, since it hides none. Every such feed is
  told, by name, and once its note has stood for more than 48 hours a
  warning under a key of its own stands beside it, so marking the note
  expected leaves the warning. A budget a session asked for in the last
  day and the harness couldn't draw on, as its budget entry says, is
  told with how many sessions missed it, the day they start rather
  than a day later. Cadence counts both kinds of finding each hour
  while spend-watch's heartbeat is current.
  `src/detect/` holds them all, and `spend-watch backtest` replays the
  forecast, the burn and the caps on the history.
- **Sources.** A feed's source that can't be read is nothing for its first
  fifteen minutes, since a machine booting or waking fails every read until
  its network comes; then a note, or a warning when only a sign-in mends
  it. It clears on the first pass that finds it back. The history keeps
  since when each source has been as it is, so a restart doesn't reset it.
- **Old turns.** A turn older than eight days is let go as the watch
  reads the logs, at most 10,000 a pass and only once a day's worth has
  aged, so the history stops growing with the months (`src/aged.rs`).
  Its hour keeps what it cost, and its minute's spend is kept for the
  burn's eight weeks and the backtest (`aged_minutes`), so no figure
  gets cheaper with age; only what reads a turn itself (yesterday's
  notice, a refusal's provider, a span's ragged hours) reads the week
  kept, and a span with a ragged edge further back is read from that
  edge's hour. A history that holds an index of turns by session alone
  (`turns_session`) loses it as old turns are first looked for, and
  none is built with one. The history keeps each session the time of
  its latest turn let go (`aged_sessions`) and itself refuses a turn of
  that session from then or before, by a trigger, so a log read again
  never counts one twice, by this spend-watch or one from before a
  system was taken back; a log met late whose session has let nothing
  go here, with turns however old, is counted and they go at the next
  letting-go. A history a spend-watch of 12 December 2026 let turns go
  from holds that one's floor for every session (`turns_floor` in
  `meta`) where it stood, and a log first met there with turns older
  than it adds nothing for them.
  A session whose only log was forgotten has its turns out of the hours
  until the log reads again, so the history says it is owed them
  (`turns_owed:<session>` in `meta`, the forgotten log's path beside it
  under `turns_owed_log:<session>`): until that log is read to its end
  none of the session's turns is let go, and under a floor kept from
  before they come back in down to that floor as it stood, while every
  other session's go as ever. A log that never reads holds back its own
  session's turns alone. A copy's turns from before its fork are its
  parent's to count, and a cut-off is one session's, so a parent whose
  turns went still counts as held, and a copy read whole while its
  parent isn't here is owed its turns the same way until the parent
  lands (its log's path kept as `its parent`); one whose parent never
  lands keeps its turns for good. The days are counted back from the
  newest turn held where the clock reads later, so a clock read ahead
  lets nothing go. The file doesn't shrink by this: its freed pages are
  written over, and only a `VACUUM` with the watch stopped gives them
  back to the disk.
- **History.** A shape that only grows is brought up to date where it
  stands, by the daemon as it starts, in minutes on a large one; a
  command reading it meanwhile is told to try again, and with no daemon
  it moves the history itself under the lock. A daemon starting then
  waits up to ten minutes in all for the lock and the database rather
  than ending, since each restart met the same move and left the budgets
  unwatched for its length; one that held meanwhile for a newer watch's
  history has ten minutes from the hold's end for the database; one
  started beside a watch that answers on the socket is told at once to
  try again. A history busy as it opens is an error a reader is told to
  try again on, exit 75, never one that doesn't read. Only SQLite's own
  word that the file isn't a database or is damaged sets a history
  aside, and as the connection opens only the first, since an older
  SQLite reads a newer schema as damaged. Any other failure as it
  connects or reads its shape, locked or a failing disk among them,
  fails the open naming the history, with the step out unless it's busy
  or locked. A missing sessions index is made without
  waiting on a writer, and left to the next open while one holds the
  history; any other failure to make it, locked included, fails the
  open. One that doesn't read is set aside, with its -wal and -shm,
  under a name nothing holds yet for any of the three, and built again.
  Each move is a rename the kernel refuses where a file is in its way,
  so it never replaces one another opener put there since. If one won't
  move, what moved is put back, the history before its logs, and the
  open fails, naming where each file is; one found gone is left to the
  opener that moved it first. Only what holds the lock sets a history
  aside or builds one; a reader beside the watch that finds one to
  build is refused, saying so, and the watch builds it as it starts.
  Each feed of a history built again is told none of its bill is kept,
  so it tells the bill again. One a newer
  spend-watch keeps, as when an older system boots again, is never
  touched: the watch holds, says so in the margin and the collection,
  and carries on once it's a shape it reads, or the newer one replaces
  it. To take the history back a shape for an older spend-watch, stop
  the watch and undo what that shape's step made, then set its schema
  back: for the twelfth, `DROP TRIGGER hour_moves_add; DROP TRIGGER
  hour_moves_take; DROP TABLE hour_moves; UPDATE meta SET value = '11'
  WHERE key = 'schema';`. Its step drops what it makes before making it, so a history taken back by
  its schema alone is still brought up again.
- **Strings.** Each finding carries a title for its row, a badge of a few
  words beside it, a note for the launcher's footer and a detail for what's
  copied and told. What asks for a look puts its note in the margin's
  footer too, which holds 28 characters, and the margin's header holds 23
  beside its name: `src/status.rs` `HEADER` and `FOOTER`.
  `src/collection.rs` lays them out as the launcher's other collections
  are: what wants a look first, then how things stand, each a figure with
  its parts a step in, then what was found. How things stand is today,
  each cap longer than a day, the budgets where there's more than one,
  then each period before, Yesterday to the last 30 days: a day's cap is
  behind today, the week ahead behind the widest cap, and behind Budgets
  the whole, then each budget nearest its allowance, a budget with several
  allowances stepping in to each. The periods sit in the collection itself, so no path goes
  deeper than three (Joel, 2026-10-26). A row of the budgets names the
  theme's mark it wears, AI spend's for a budget and a clock for a window,
  and a day's row a day's; its role colours it, muted at rest. A window
  is named by its feed's label, written in Title Case at the source as
  the contract's README says, or for its length when no feed reads it
  ("Five Hours", "Week", "Premium Day"); its figure says the window short
  ("85% of 5 h"), and a sentence names it with the glossary's word after
  it, "near the Week allowance" (VKCF3Z, 2026-11-07). Each row with a
  drawer brings it ready: a period's facts, and `src/drawers.rs`'s for a
  budget, a window and a cap, its quiet row's with no dollars, so the
  shell only names each fact by its id.
- **Telling.** Notes stay in the collection. Warnings and alerts are told
  once as a notice, at most three a week outside a cap's, and withdrawn when
  they no longer hold or are marked expected. No notice holds an amount, and
  while the screen is shared the shell shows the quiet strings. Nothing is
  ever sent anywhere else.
- **Pace.** A pass costs about half a second on four months of heavy use
  (700,000 turns), because the history keeps each hour's turns summed as
  they're added, and a pass reads those rather than the turns. The daemon
  keeps those sums in memory and rereads only the hours `hour_moves` says
  moved since its last pass. The machine drops them from its cache within
  30 seconds, so every pass used to read them back off the disk: about 60 MB a pass
  on 2026-11-24, 1.3 to 3.6 MB a second. A name those sums and a pass's
  pieces bear (a session, a model, a quest, a budget) is held once by
  whichever keeps it and pointed at (`src/name.rs`), and a window's turns
  are laid out once: with each row holding text of its own, and the turns
  held twice while they were labelled, a test's process on a Mac stood at
  372 MB after one pass over 263,634 hour rows and 618 MB after three on
  2026-12-12, where it now stands at 210 MB and 248 MB.
  `cargo run --release --example picture_memory` takes such figures again
  (`examples/picture_memory.rs`): on that Mac that day, each read after
  the first taking one hour again, it said 209 MB after one read, 204 MB
  after two and 248 MB after each of the third to the eighth, the picture
  still held. It says two figures a read, and those are the first of each
  pair. They are a picture's memory on one Mac and less than a daemon's:
  its history holds that many hour rows and no turns but the one a
  session spends between reads, and no log is read and no detector runs. The
  crate's checks compile it and none runs it, and why the third read adds
  about 40 MB that later ones don't isn't known. Finding the
  logs is the other cost: on 2026-11-22 the reviewers' pattern read 36,295
  folders for 1,283 logs, 42 seconds a walk on a busy disk and about 4 MB
  a second all day, almost all of it councils finished weeks before. So a
  settled folder is left (see Agents), and each pass hands the watch the
  folders it found rather than the watch walking again. Where inotify
  can't be had, pi's sessions folder can't be made (the daemon makes it
  before pi's first run, readable by this account alone as the pi module
  keeps it), or the watch can't be read, the daemon polls until it's
  restarted, saying so and why once in its journal, and each poll is a
  whole walk, the old cost. A count that looks late, or a daemon polling,
  is mended by `systemctl --user restart spend-watch`, which forgets what's
  settled at the price of one whole walk. It runs five
  minutes after its last pass ended, whether the logs grow or not, as
  soon as its socket is asked to `refresh`, and at once as it starts.
  The five minutes are counted by its own clock, which stands still
  while the machine sleeps, or by the wall's, whichever says more has
  gone by, so a laptop woken makes its pass at once. A pass that failed
  is tried again half a minute on.
  While the logs grew a pass once came four times the last one's length
  after it, 30 seconds at the least and two minutes at the most, and
  with some ninety sessions writing they always grow: on 16 December a
  laptop's watch used 128.1 s of processor time in the 2,729 s since its
  start, 4.7% of a core, and read 128 MB of its own history in one
  minute, each pass making its picture again though little had moved.
  So the figures the shell draws, a feed's record and a warning come up
  to five minutes and a pass late. The harness's runs and quests are
  read each five minutes by a clock of their own and bring no pass, so
  what they say reaches one up to five minutes after it is read. Only a
  pass reads the logs, so the pace a feed is told, working or idle,
  follows pi by up to five minutes and a pass. A pass
  reads its hours from the history, and once the machine drops them
  from memory each pass reads them from the disk again. On 24 November
  that was about 60 MB in a pass of 8 to 40 seconds, 1.3 to 3.6 MB a
  second with passes 30 seconds apart; the half second above is a pass
  whose hours are still in memory. `budgets.json` is stamped as a pass
  starts, so it ages by that pass, the five minutes and the pass that
  replaces it: a pass of up to two minutes keeps it within nine, inside
  the eleven minutes below, and with a minute to spare it stays inside
  them for passes up to two and a half, or up to a minute and a half
  where one pass between fails. Past the eleven minutes every session
  that asks for the budgets makes a pass of its own over the whole
  history. A pass longer than two minutes
  says so in the journal, as past what a pass is given after the five
  minutes between passes, with each of
  its steps' time, the megabytes and page faults its thread waited on, and
  the pages the service swapped in from the disk and from compressed
  memory, so the step it waited in and what it waited for are named. The
  megabytes count a page swapped in from the disk as well as a file's, and
  the swap-ins are the whole service's, the only place the kernel splits
  them. A start says the same of itself in the journal once its walk of
  the logs has ended, whether or not they could be read, and before any
  pass, in four steps: `turn`, its wait for the history's lock and any
  time held for a newer daemon; `history`, the opening, with any wait on
  a busy history and a move to a new shape; `setup`, the hub seeded from
  the vocabulary and the collection and budgets last written, the
  socket, the watch and the harness's read; and `walk`. A start stopped
  in its first pass has then still said what its walk cost; one stopped
  in the walk, or before it, says nothing. The first pass to work after
  it is said however quick it was, with how long after the start began
  it ended and, before its own steps, what lay between the start's walk
  and it: the feeds laid out and started, the pace read from the history
  and, where earlier passes failed, each of them and the wait after it.
  Both lines' times are the daemon's own clock's, which stands still
  while the machine sleeps, so a start slept through reads shorter in
  them than between the journal's stamps. A daemon that keeps the history writes
  no status and no heartbeat until that pass, so the two lines are the
  one word of when a start was done and what it cost. From then the
  status last written is said again under a new heartbeat 30 seconds
  after it was last written or said: between passes, as a pass begins
  whenever the last was, and as a step of a pass ends, so a reader can
  tell a stopped daemon from a quiet one or one at work. Nothing beats
  inside a step, so one step longer than a reader's two minutes of
  silence still shows the watch as stopped until it ends. A pass's own
  status is stamped by the wall clock as it is written, as each beat
  is, and none is said again, between passes or inside one, once no
  pass has worked for eleven minutes of the daemon's own clock. Inside
  a pass that is counted from when the pass writes its own status;
  once it has ended, from the end of its clearing, a few steps later.
  So a pass that works but reaches its write more than about six
  minutes in reads as a stopped watch from
  eleven minutes after the last pass ended until it writes; the
  journal says so once a silence, as the first step ends past that,
  where a pass that fails says so only at its end. A pass that begins
  past the eleven minutes says it as its first step ends, unless a
  pass before it said it and none has worked since: while passes fail
  the line is said once, not once a pass. After a start the eleven
  minutes are counted from the daemon's beginning until a pass works,
  or from the last status it said while it held for a newer watch's
  history, which says one each heartbeat. The line says which its
  count began at: «no pass has worked for 11 minutes» after a pass
  that worked, «none has worked in the 11 minutes since the watch
  began» or «since the watch last said it was on hold for a newer
  watch's history» after a start, where none has worked for longer
  than the count, or ever. A hold that ends tells the journal so,
  with how long it held.
  A write ends the silence and begins the count of another: a pass
  slow for eleven minutes after its own write says so once more, in
  words of its own, that it wrote and when. The clearing, a pass's
  last step, says neither line: the pass has ended, and its own line
  says what the clearing took. Every pi
  session asks
  `budgets --json` as it starts, all of them at once when an update
  reloads them, so without a session it answers with the last pass's
  `budgets.json` while the daemon's socket still takes a connection and
  the file is within eleven minutes, as long as the daemon beats without
  a pass that worked, rather than a pass each that took 20 seconds under
  load (2026-11-07). The lines a person asks for, `budgets` alone, are
  laid out from that same file, since the pass they once made each time
  took 135 seconds over a 2.9 GB history (2026-12-07); only
  `budgets --session`, whose spend the file doesn't hold, still makes
  one. A period cut one way, `report today by budget`, is
  laid out the same way from what the watch's last pass summed, each
  period under each cut, which the socket tells as a `tally` while that
  pass is within the same eleven minutes, and the report says which
  pass. With no watch to ask, the command reads the history for its
  spend alone, leaving out the waste, the work and the shares rebuilt
  that were four fifths of a whole read, and gives up after four
  seconds unless asked to `--wait`, giving what the watch last wrote
  for it in `collection.json` and exiting 75. On 28 November a whole
  read of a 2.3 GB history on a disk 60% pressured ran past 170
  seconds and printed nothing.
- **Memory.** The unit names `MemoryHigh=1536M` and no `MemoryMax`
  (`home.nix`, held by the check `spend-watch-holds-its-cache-back`, which
  reads the unit's text and not what a machine runs). What the daemon
  reads and writes through the cache is charged to its unit: on
  2026-12-12, in the eight minutes after a start, the unit peaked at
  2,855 MiB where the daemon itself never held more than 672 MiB, in the
  slice a machine short of memory asks first. Past the line the kernel
  takes memory back from the unit alone and slows it: its cache, where
  that is what it holds over the line, as after a start. Where the
  daemon's own memory passes the line there is no cache to take: the unit
  stalls, what it holds goes to swap, and nothing ends it or starts it
  again. The line itself ends nothing, since no `MemoryMax` is named;
  `systemd-oomd` may still end the unit, as any group, while the account
  stays short of memory (`modules/memory`), and a unit stalled at its line
  may add to the pressure it reads. The figure is the daemon's own peak
  plus the 511 MiB of cache it rested at, 1,183 MiB, and about three
  tenths more. It is one machine's figure, and the feeds the daemon
  starts are charged to the unit too. One start has run under the same
  figure, set by hand later that day on a history of 426 MB: it peaked at
  840 MiB and was never slowed. None has run under the unit's own line.

  `high` in the unit's `memory.events` counts the times the unit was
  slowed at the line, so some at a start are the line at work. The sign
  it is too low is `high` still rising at rest together with a pass past
  its two minutes that wasn't before the line, or the daemon's own
  resident memory near the figure. `systemctl --user set-property
  --runtime spend-watch.service MemoryHigh=infinity` lifts it at once.
  That setting outranks the unit's figure and no switch undoes it: it
  stands until the account's systemd ends, as at a reboot, and a figure a
  later switch brings is masked meanwhile, the check still passing. By
  systemd's manual `systemctl --user revert spend-watch.service` takes
  such a setting back; that hasn't been run here. The figure comes down
  once the daemon holds less of its own, which was 497 MB resident at
  rest that day over 263,634 hour rows.

## Working on It

The crate is a library with a thin `main.rs`. Its tests run as it builds;
`direnv exec . cargo test` runs them here, and `spend-watch import` followed
by `show`, `report` or `budgets` tries it on the account's own logs without
the daemon, with a config whose state lies elsewhere.

`feeds/` holds the feeds kept beside the watch, each a crate of its own
with its tests and checks: [`feeds/claude/`][3] speaks for a Claude plan,
its five hours and its week, and the module gives it to a machine as
`claudePlanFeed`.

`examples/` holds the measures run by hand and by nothing else, each a
Cargo example the tests' build and clippy compile: `picture_memory.rs`
takes again what a picture of a long history holds in memory, as Pace
says above. They are part of what the package builds from, so an edit
to one starts the watcher again at the update that carries it.

[1]: home.nix
[2]: contract/README.md
[3]: feeds/claude/README.md
