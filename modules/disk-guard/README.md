# The Disk Guard, Explained

What explains how the guard works, for a session whose work needs it.
What a session must hold to is in `AGENTS.md`, beside this.

«How It Decides» is one long list of points, each opening with its name in
bold and found by searching for it, in this order: Bands, Order, Spacing,
Sizing, A tree's stamp is its subvolume's, Dating hyphae's scratch, Windows,
Use, Measuring, Pacing, Length, Stopping, Removal, Replaced builds, Freezing,
Nix, Footprint, Account, The page, The count, What keeps the store, Swap's
most, Status, A measure sizes only what changed, A place costly to walk
rests, Wear, Written each day, The ledger, Keeps, Clears, Holds, Notices,
Pains and A Mac. The sections after it each explain one thing the guard does.
«Where Things Live», ahead of it, says where a guard's own files lie on a
machine; what each source file holds is said by its opening comment.

## Where Things Live

Each source file opens with a comment that says what it holds, and a
folder's files say it between them: `src/lib.rs` lists the modules, and
the cases lie in `tests/guard/`, a file for each module. No table here
says it a second time: one did, came to lack 35 files, and nothing held
it to the source.

What no one file says is where a guard's own files lie on a machine. The
machine's guard is `disk-guard system`, and each account's is
`disk-guard user`.

| What                 | The machine's guard               | An account's guard                   |
| -------------------- | --------------------------------- | ------------------------------------ |
| Its config           | `/etc/disk-guard/config.json`     | `~/.config/disk-guard/config.json`   |
| What it keeps        | `/var/lib/disk-guard`             | `~/.local/state/disk-guard`          |
| What it keeps, a Mac | `/var/db/disk-guard`              | `~/.local/state/disk-guard`          |
| Its status           | `/run/disk-guard/status.json`     | `disk-guard/status.json`, see below  |
| Its status, a Mac    | `/var/run/disk-guard/status.json` | `disk-guard/status.json`, see below  |
| Its socket           | `socket`, beside its status       | none                                 |
| Its log              | the journal, `disk-guard.service` | the journal, the account's unit      |
| Its log, a Mac       | `/var/log/disk-guard.log`         | `~/Library/Logs/disk-guard.log`      |

The folder a guard keeps things in holds its journal, `journal.jsonl`,
and every file it keeps between runs, each named by the module that
writes it. An account's status is in its runtime directory,
`/run/user/` and the account's number, and on a Mac in the folder macOS
keeps for the account's temporary files («Status», below). An account
that sets `XDG_CONFIG_HOME` or `XDG_STATE_HOME` has its config and what
it keeps there. `src/cli.rs` holds all of these but the logs, which
[`nixos.nix`][nixos], [`darwin.nix`][darwin] and [`home.nix`][home]
name.

## How It Decides

- **Bands.** Each filesystem a source or the store lies on is healthy,
  filling, nearly full or critically full by its free space (25%, 10% and 4% by
  default), and a pass reclaims towards the target (35%). A forecast starts a pass
  before the next band arrives; a profile's generations under a week old
  go by a rule of their own («Young generations», below). Btrfs pools
  are one filesystem however many subvolumes they hold. A writable
  subvolume reached through the same mount, as
  the work broker clones each tree, is walked into and reclaimed from as any
  folder is, and one that is what goes or lies in it, as each hypha's
  scratch is made and as a work snapshot moved into one does, goes whole;
  a mount and a read-only snapshot aren't, and a removal that meets one
  ends there, saying "another filesystem" or "a read-only snapshot". A
  subvolume the account may not write is no such end: it's gone into as
  a folder it may not write is, its mode widened where it's the
  account's own, and what still refuses is handed to the machine's
  guard. Emptying stopped at every
  subvolume until 9 December, when a laptop's guard had three trashes,
  each holding a subvolume, that it had failed to empty on the 3rd and 4th.
  A filesystem in an image on another, mounted
  from a loop device to discard, as cargo's build disk is, frees its host as
  it frees itself: a pass reaching for room on the host is offered what the
  image holds too, by the host's band, and syncs the image before it
  measures (`backing.rs`). One that doesn't discard frees only itself.
- **Steps.** A guard steps every five seconds: it measures each disk
  and decides by what it reads. An account's guard eases to a step
  every fifteen while every disk it watches reads healthy, measured
  and a tenth of the disk or more clear of its first band, and is
  back at five the step one reads nearer than that or has fallen as
  fast as a hundredth of the disk in fifteen seconds since the read
  before, a third of that over a wait of five; as it is after a step
  that failed, one that left a disk it watches unmeasured and the
  first to read a disk (`src/stepping.rs`). A disk falling slower
  than that takes over two minutes to its band from there and is
  stepped every five seconds for the last tenth of the way. Stepping
  every five seconds on disks nowhere near a band cost one laptop's
  account 19.4 s of processor an hour (18 December 2026). It never
  waits longer than fifteen, and the machine's guard doesn't ease,
  which answers a disk both watch no sooner: the reach and the
  freeze are the account's, so a writer that takes a tenth of a small
  disk inside one wait is answered up to ten seconds later than it
  was. The room is of free bytes alone: a Btrfs disk short of room
  for its metadata is read as critically full that much later too.
  What was reasoned from looks five seconds apart keeps them: a guard
  doesn't ease under a writers' hold, so a call's end settles over
  as many looks as it did, nor after a step that itself took five
  seconds or more, so two looks at the power are never further apart
  than a guard's that doesn't ease and the charger's going is doubted
  as it was. What an eased guard heeds up to ten seconds later than
  it did is what a step reads from outside: a clear asked for, which
  starts at the guard's next step, a writers' mark or a call
  beginning, a notice put away on the desktop or refused by it, and
  the charger's coming or going, which is taken at the second look
  that reads it, up to thirty seconds on where it was ten.
- **Order.** Below healthy a pass takes, in turn: waste (orphaned targets,
  oversized logs, Nix's leftover build directories, and what a killed git
  left staged in a repository no git works on now), Nix generations and
  garbage, idle build variants and cold scratch, producers' own collection,
  caches cheapest to refill first (from their own band on, and before it
  once nothing has written to one for a week), idle targets and installs, older builds a
  newer one of their crate or unit replaced, and last what is occupied. Waste,
  which costs nothing to lose, goes largest first; the rest of a group
  goes longest idle first. While
  healthy, routine upkeep takes what's due every six hours: on the charger,
  ten minutes after boot or resume, however busy the
  machine, since a workstation that's always busy would otherwise never
  be tidied. A battery is the person's, whatever its charge, so upkeep,
  the store's routine listing, deduplicating and the nightly count all
  wait for the charger and go at the first step on it; only a disk
  whose healthy band lets it past 70% used, where no band answers yet,
  is still upkept on a battery over half once it's at 68% used or
  more. Under the bands a guard has unless told, healthy to 75% used,
  that is every disk from 68% to 75% used; a band that ends at 70% used
  or before never takes it. One such disk brings upkeep to every disk
  watched, since when upkeep last ran is kept once for the guard and
  its survey walks every source. What makes upkeep due at once, a new
  boot, a guard with new rules, a builds disk past its budget or a
  snapshot's builds an hour unused, waits for the charger with it.
  Off the charger the status says what routine work waits for, and
  three days bound the wait («What Routine Work Waits For», below).
  Only an overloaded machine, its tasks stalled on the disk, memory
  or the processors 75% of the time, holds upkeep and the store's routine
  listing until it recovers; a disk past healthy is answered all the
  same. Short of nearly full, the store's listing runs at idle priority,
  and begins only while, over the last minute, all tasks stalled at once
  no more than 5% on memory and 10% on the disk (`roomy`): on 23 November
  a filling store's listings ran 10 to 15 minutes at 17 to 36 on the
  disk. A filling store's waits six hours for room at most, then begins
  at idle priority anyway, so a machine that never quiets still lists it
  before it's nearly full. Nearly full, it can't wait for room. It comes
  at once, too, on a new boot, a guard with new rules or a path a
  producer watches saying something new since it last ran. A tree newly
  spent, its last holder or hypha ended, is noted in memory instead, and
  at the next spare moment, which a battery over half is to this pass
  alone, a pass surveys only the sources that reach
  into it, walking each root only there, so what an owner leaves never
  waits hours for the routine. On 2 December each session's end brought
  a survey of every source, 12 GB read to free nothing, six in three
  hours. What a path says is a link's target, a file's length and
  start, and a folder's names three levels down, not when it was
  written, since a tool that rewrites its links unchanged each round
  would otherwise set off a walk of every source each time. Of anything
  else, a FIFO or a device, it says only the length and never opens
  it: a FIFO opened to read waits for a writer, and would hold the
  guard's step, with every pass after it, for good. A producer
  whose watched path said something new runs in that upkeep whatever its
  schedule, as a cache gaining a version ends an older one's use, but no
  sooner than an hour after it last ran: one cache gained a build
  every 12 minutes or so, and 638 of the 856 runs that set off from 29
  November to 6 December freed nothing, while its rule lets a build go
  only a day after it is written. A pressed pass waits the hour too,
  and what it watches is read again once the hour is up. Upkeep
  that kept something only the system daemon could have vouched for,
  while it couldn't be asked, as when a switch restarts both daemons,
  comes again ten minutes later, or once a survey's spacing ends if
  that's later, and once: a second such in a row counts as done, since
  on 27 November a system daemon busy with its own passes went unheard
  upkeep after upkeep, and each came back for a walk of 15 GB.
- **Spacing.** A pass that walks every source waits after the last one
  ended twelve times as long as that one walked, at most three hours,
  kept across restarts, so a survey slowed by a busy disk waits the
  longer for it. On 27 November surveys of 15 GB apiece walked for 32 of
  50 minutes, each for a reach that ended waiting or an upkeep that freed
  nothing, and seven spaced at most half an hour read 136 GB while none
  freed more than 1.3 GB. A survey a stop or a failure cut short is
  spaced by what it walked too. A disk worse than filling never waits,
  nor one forecast to be within a pass, whose pass starts early so it's
  done before the band arrives, nor the store's garbage, which needs no
  survey, nor upkeep for builds that went an hour unused in a snapshot,
  which go within a minute on the charger. Those mark every disk
  watched, and each disk's mark goes only with an upkeep or a reach there
  after a survey of every source, since a pass is offered only what lies
  on its own disk: a producers' or a clear's pass, which walks only its
  own sources, a reach that met its band first, or a disk that rested or
  was held off judges none. A guard restarted while any is marked marks
  every disk it watches again, as which they were isn't kept. Upkeep
  merely due again waits, since it walks every source as any does: the
  retry ten minutes after one the system daemon went unheard for, the
  retry after one left unfinished and a builds disk's hourly upkeep past
  its budget each come once the spacing ends.
- **Sizing.** A survey walks a candidate to size it only when its stamp
  moved since an earlier survey sized it: the newest change time of the
  entry and of its folders one and two levels down, a plain file's own.
  It goes into a writable subvolume as the walks do, so a target made at
  the top of a tree the broker cloned moves its root's stamp too.
  A file made, renamed or deleted in any of them moves it, so a target
  cargo builds in again moves by its profiles' `deps`, `build`,
  `incremental` and `.fingerprint`. A write to a file already there, or
  anything three levels down, doesn't: a new incremental session, made
  in `incremental/<crate>/`, leaves its target's stamp where it was, as
  a small crate built on Linux showed. On 27 November seven whole
  surveys walked every candidate afresh for 136 GB. A size known this
  way adds nothing to the survey's shared blocks, nothing about idleness
  or use comes from it, and a walk a stop cut short keeps no size. The
  record is kept in `sizes.json` at a guard's first whole survey and then
  once an hour at most, and only when it differs from what the file
  holds: on 11 December a laptop's guard wrote its 12.8 MB after each of
  24 to 208 whole surveys a day. That is the first whole survey an hour
  or more after the last keeping, and a stop keeps nothing. A restart
  walks what changed while the guard was down and what the guard before
  sized since its last keeping. Its first whole survey counts as
  `sized_unkept` on its `survey` line in the journal, none said as 0,
  each entry whose stamp moved between the survey kept and the
  beginning of that guard's last: a part of what the wait costs, which
  leaves out a size walked again for its age and takes in what that
  guard never sized, a build in use then, scratch too young to offer
  or what a survey a stop cut short never reached. A file of
  another version, or one that can't be read, starts it empty. A size
  walked more than six hours ago is walked again, oldest first, a tenth
  of the record or a minute of walking per survey at most, which is what
  counts a change deeper than the stamp reads. The last whole survey,
  which only `disk-guard plan` reads, is kept where it lasts until the
  next boot and takes no write to the disk, in the folder under `/run`
  an account's guard keeps its status in, and beside the memory on a
  Mac, which has none, or where that folder refuses the write: the
  one the folder took before goes and the write is made once more,
  so a folder with room for one survey and not two keeps each; one
  that refuses still is said once while it stands, and no write
  that fails leaves a part of itself behind. What a writer killed
  mid-write left is cleared as a guard starts, from its state, its
  folder for the boot and beside its status. An
  account's lasts while the account has a session or lingers. The
  machine's guard keeps none, since no plan reads it, and clears those
  a guard before it kept beside its memory and its status.
  A plan reads the later of that and one beside the memory, as a guard
  from before leaves after a rollback, and surveys for itself where
  neither is there, as after a boot. A guard whose `--state` is named by
  hand keeps none for the boot and, unless its config leaves
  `status_file` off, writes its status as `status.json`
  in the folder named, where the machine's guard so tried listens too,
  at `socket`: so one tried beside the machine's own writes nothing
  where that one reads and takes no socket of its. No command reads a
  status there, which is on a disk and so outlasts the boot, and no
  account's guard asks a socket there: a machine's guard so tried is
  spoken for by none, and takes the store's disk up by its own
  judgement beside the one that runs. An account's guard so tried
  still asks the machine's own, as the account's own does, so its asks
  are that guard's to do and share its turn with the account's own.
  The guard's own folder named by hand is a trial like any other. The
  socket is opened to every account by its name, so the machine's
  guard is tried only in a folder no other account can write; one
  whose socket can't be bound, as where the folder's path is too long
  for a socket's name, fails at its start, naming the socket. A state
  moved by the environment alone isn't told from the machine's own.
- **A tree's stamp is its subvolume's.** A folder that is a Btrfs
  subvolume of its own holding no other, as every tree a broker clones
  is, is stamped by the subvolume's record instead (`subvolume::whole`):
  the time of the last change anywhere in it, which any account may ask
  for with one question, and so are such folders one and two levels
  down in a folder that is listed. That is exact at any depth, where a
  listing misses a target three folders down for a day, and reads
  nothing of the tree: on 8 December a survey that spared 1,690 trees
  still read 2.3 GB, and the marks' hourly walk 1.4 GB, stamping them.
  One that holds a subvolume is listed as before, since a write in that
  one moves only its own record, which the listing asks for in its
  place, and so is a folder inside a subvolume,
  whose record moves with every write beside it. The marks and the
  surveys stamp roots and the folders under them the same way. Known
  and left: a machine that went down hard replays what was synced
  without moving the record, so a tree's stamp can hold over a file
  synced in the half minute before; its walk comes again for its age
  within a day and ten hours, and a size within six. The first walk
  after a guard with this starts goes into every tree once, since a
  stamp kept from a listing is no record's.
- **Dating hyphae's scratch.** An entry of a working hypha's scratch is
  dated by its newest write four levels down, and a survey that finds it
  too young to offer keeps that date, in `sizes.json` too: only a write
  moves it, and only later, so the entry is read again only once its
  window from that date is up, six hours in `tmp/`, twelve beside it, two
  days where a live session works. On 8 December a laptop's guard read
  3 GB every hourly survey dating every entry afresh. An entry whose times
  are set back, or one swapped for an older by its name, stays as young
  as the one found: kept for longer, never shorter. `src/scratch.rs`
  holds it. On a disk no pass reaches past filling for, by its band or
  a forecast's, an entry of `tmp/` a survey offered is dated again only
  once such a disk could take it, a week from the write found, and is
  offered until then as it was found, so a holder's row and a preview
  still count it. On 9 December, its disk filling, a laptop's guard
  read 1.7 to 3.6 GB a survey dating 60,496 entries between six hours
  and a week unwritten, none of which its pass could take. One so
  offered is read whole again before it goes, as a live hypha's is.
  What a hypha no live session works on left beside its `tmp/` is
  offered the same way: that day a survey dated 4,723 such folders
  four levels down, most of the 2.3 GB it read of hyphae's scratch, and
  such a disk takes none under a week. A
  link is dated by itself, so a build's root still goes at a day. A
  worse band, a forecast of one, or a clear asked for dates all again
  at once (`src/daemon/short.rs`, `sources::dated_after`).
- **Windows.** How long a thing has to sit idle before it goes narrows with
  each band, and counts only time the machine was awake. Even while healthy,
  waste goes, and so does what nobody has used for long: a build after a
  week, an install after two, a replaced build after three days, a core
  after a week. A build in a tree a live session works in, and a
  development shell's link there, waits a day unused on a filling
  disk and a nearly full one (`session_keeps` on the workspaces
  source), where a tree nobody works in keeps one six hours and two:
  the tree is one a hypha still going lists while a session lives on
  it, as a session lives for a hypha's scratch, or one a broker's
  record names a running holder or a parked session of. A session's
  process lives by its start ticks or, where its record keeps none,
  by the second it noted, as a Mac's does. By the table alone a disk
  nearly full takes each build two hours unused, and one its session
  wants again is built again, which frees nothing that lasts: that is
  read from the table and not yet measured, and the day is a first
  figure. A critically full disk waits for neither, no band waits
  longer than a healthy disk does, which for a link is as long as its
  own source keeps one, and a build someone sits in is kept as long
  as an empty tree's. A span shorter than a band's own clock, `0s`
  too, leaves that clock as it is. The keeping is for builds and
  links alone: an install keeps its own clocks, and so does a crate's
  incremental directory, as it does in a tree someone sits in, where
  a session that iterates on a crate dates the directory by writing
  it. A tree must lie in a folder walked for builds or
  searched for links, as one a README spends must, whether a hypha
  lists it or a broker's record names it. A hypha whose README won't
  read lists what nobody can say, so its trees keep the shorter
  clocks; sessions' records that won't list, or hold one a fault of
  the moment keeps from being read, rule no hypha out, so
  every hypha going keeps its trees so, and the log says why they
  won't read, asking for a hand, until they do (`survey_says::Unlisted`).
  A pass over a whole survey that ran out short of its room says in
  the log how many builds, with their bytes, and how many links it
  left only for a session, each time the count or the band on a disk
  changes, and the first pass to leave none says that once
  (`src/pass/sessions.rs`). Each pass's row in the journal carries
  the three as `left_for_sessions`, or none where the pass has
  nothing to say of them, so passes between two lines compare by
  their rows. Those lines and the journal set the day:
  a build that goes and is made again inside it wants it longer, and
  builds left only for sessions from one line to the next, with the
  band as full, want it shorter, towards six hours. What belongs to
  something that has ended goes once it
  rests: a concluded or retired hypha's scratch ten minutes after its last
  write, and the builds in every tree its README lists, at once, whatever
  the band. So do the builds in a tree the tree broker's records say no
  running process holds and no session a pi host's roster holds, or a
  marker says is parked, was cut
  for (a restarted host resumes its sessions under a new process, while
  the record goes on naming the old one), unless a hypha at work lists
  it (a hypha parked on the bench or for someday isn't: its builds are a
  cache). A hypha's README is read whole, between its two fences, or
  not at all, and one that won't read may be going and may list any
  tree: while one in any source's folder of hyphae won't read, or a
  folder won't list, no tree's builds are cleared as nobody's or as
  an idle hypha's, and the daemon's log says which won't, once, in a
  line that wants a hand, and again once all read, at the look each
  minute that finds it and after the surveys of a step that passes;
  a plan's guard says nothing of it. The look dates each in the
  guard's memory, by its last write as it was first found and no
  later than the look, so the account can say how long, and it keeps
  the trees found spent before as found, so only a tree that ended
  meanwhile is walked once all read, and a tree held again since, or
  one a live session came to work in, isn't. A finished hypha's tree
  is spent whoever is unread, so its own pass doesn't wait on them,
  unless a session lives on a hypha that says nothing: that session
  works in trees nobody can name, so no tree is spent until its
  hypha reads. A
  tree a README lists is cleared by only where it leads strictly
  inside a folder walked for builds and holds none of them: an entry
  left empty, the root, a home folder or a link to one would make
  every build beneath it its hypha's, for a finished hypha and an
  idle one alike. It is judged by where it leads, and handed on so,
  since a build's checkout is named as it resolves: a home reached
  through a link has READMEs that spell the link. The disk is asked
  where an entry leads only where it is written under a walked
  folder, as the config spells it or as it resolves: a README is
  text a session wrote, and one entry under a mount that hangs would
  stop the guard's step. A tree that is gone leads where what is
  left of its way does. An entry that names
  no such tree is said in the daemon's log once in its life, in a
  line that names the first three and counts the rest and wants no
  hand, since a hypha may list a folder it never built in, or a tree
  of another machine. A README can name any one folder inside
  a walked folder,
  a git top or not, and a build is spent by the nearest listed tree
  that holds its checkout: one a live session works in, as near or
  nearer, keeps it from a finished hypha that lists the same tree or
  a folder above it, and such a tree isn't counted spent until that
  session ends, which is then its end, with a pass of its own. A
  tree a session works in is held to the same folders, and one that
  won't say where it leads keeps as it is spelled. A tree that lies
  outside every walked folder
  spends nothing, though what it built lies in one, which fails
  toward keeping. A tree a broker's record names is the broker's
  word, taken as it stands, and one its holder still runs in is held
  as it resolves; the pass an ended tree gets to itself
  leaves to upkeep one that leads, by then, above a walked folder,
  every folder beneath which it would walk whole
  (`src/workspaces/quests.rs`, `src/daemon/quest_trees.rs`,
  `survey_says::Unread`). A build in
  a snapshot the broker pinned at a commit, its record shareable and its
  path the build's git top, goes an hour after it was last built in,
  unless a session sits in its tree, whoever holds it and whatever the
  band: nobody edits a snapshot, and the session that cut one for a gate
  goes on long after the gate, so its holder ending says nothing. In such
  a snapshot a crate's older build goes once an hour unused, even while
  the next gate builds, and its incremental sessions go while nobody sits
  in the tree, since rustc's locks keep the one a build uses. The guard
  makes upkeep due the moment the soonest of these passes its hour. A
  `cargo` source given a `budget` (a size, or a share of the disk its
  first root is on) keeps its builds newest first while they fit; past
  it, the least recently used go whatever the band. A build a session
  sits in, or one used within the last 15 minutes, counts but stays, a
  build already spent takes no room, and a build a cargo runs in, which
  holds its lock, is never offered. For the budget alone, a build is
  used when a cargo last wrote it or when the watch on opens last heard
  anything right in its profile or `deps` opened, as every cargo opens
  its profile's `.cargo-build-lock`: a cargo that finds every unit fresh
  writes nothing, so a run of checks over an unchanged crate would
  otherwise look idle between them. Any reader of a profile, such as
  rust-analyzer or a backup, holds its build back from the budget the
  same way, which costs room, never a build in use. Other windows read
  writes alone, so such a reader holds none of them back. The 15
  minutes hold only where this guard's own marks have heard a build's
  folders, as they are now, for 15 minutes of awake time without a
  gap; a folder is told by the file handle its mark was placed through,
  which a folder made anew never shares. The handle and the mark are
  read through one descriptor, so a folder renamed between them can't
  lend its handle to another. A build not marked since the guard
  started, one whose profile or `deps` was made anew since its mark,
  one after lost events, and every build where nothing hears, as on
  macOS, in `plan`, or once the watch or its listener fails, keeps the
  hour, and the guard says how many folders it couldn't mark and why.
  A record it can't parse counts as lost events. So does a failed read,
  after which the listener tries again a second later; five failed
  reads in a row, or a panic, end it. A guard whose listener ended, or a daemon with no
  watch, forgets what it watched and marks nothing more, in its saved
  record too, so it and the next guard keep replaced builds until they
  have watched them afresh. `plan` and `explain` never listen, and read
  what the daemon watched. A
  budget that comes to nothing, as a share of a disk that can't be
  measured does, is none. While the first root's
  disk holds more than the budget, the guard makes upkeep due, at most
  once an hour, so a build stays until the first look after its 15
  minutes. Cargo's shared builds folder held 63 GiB on 17 November, 59
  of it written within a day, which no idle window reached, and 56 GiB
  against its 20 on 18 November, 55 of it used within the hour, so the
  floor came down from an hour. Incremental sessions are most of what a
  one-shot build writes and never reads again, so one-shot runs should
  set `CARGO_INCREMENTAL=0`: gates, councils' builds, and clippy and
  test sweeps. Nothing here sets it; each run's owner does. A session
  iterating on a crate keeps incremental builds, since quick iteration
  is the point of them, and the budget takes them once it moves on. A temp entry
  nothing has changed since the last boot goes whatever the band and
  whatever its name, since whatever made it ended with that boot. A browser profile in the `tmp/`
  of a hypha still at work goes once nothing has changed in it for an
  hour: a browser run for one job makes a fresh one and leaves it, and a
  browser still running it keeps it in use. Anything else in that `tmp/`
  goes once nothing in it has been written for a week, a day once the disk
  is nearly full and six hours once it's critically full, unless a process
  works in it: a hypha at work may come back for what it left, but on one
  laptop those folders held 124 GiB, a quarter of it a week unwritten.
  The week is its source's `temp_keeps`: a machine held to more free room
  says a shorter term, and no band but the last then waits longer than
  it says. Neither it nor `live_temp_keeps` may be under the six hours a
  critically full disk waits. An entry of a hypha no live session works
  on is dated where it is surveyed alone: one written between its survey
  and the pass that reaches it, hours on, still goes.
  What such a hypha keeps beside its `tmp/`, its labs, clones and runs,
  dated by the later of its writes and what was last heard opened in it,
  goes the same way after a week, two days once the disk is nearly full
  and twelve hours once it's critically full, but for its handover and a
  folder of GC roots, whose links keep what running programs read. A
  folder mycelium's ledger says the hypha shares between machines stays
  too, and so does a whole workspace sharing any once its hypha is over:
  a hypha at work on one machine is idle on the others, and on 6 December
  a laptop's guard took three shared folders 12 hours unwritten, which
  the share then took from the machine at work on them. The share takes
  them away itself once the hypha has ended everywhere. Each realm's node
  keeps its own ledgers, so the guard reads every realm's the machine
  joins, and asks them again just before a pass takes what they spared,
  since a hypha can start sharing hours after the survey. A ledger there
  but unreadable, not an object, without mycelium's `files`, or naming a
  folder other than by its bare name keeps every folder. The guard's log
  (the system journal, or a Mac's log file, not `disk-guard journal`)
  says which ledger and why, a reason past 203 characters cut in the
  middle, and where in the ledger its reader stopped, as it does of a
  folder of ledgers not there: once each start, and again only once a
  survey reads that ledger whole or finds it gone, then meets it
  unreadable again, or meets it in other words. The place is a line and
  the bytes into it, so on a ledger of one line what `head -c` takes,
  and for a missing `files` it's the object's end. It moves with a
  ledger's length, so that alone isn't other words, and is as of the
  line's time: a ledger written since may hold the fault elsewhere, and
  a restart says each afresh. A realm the machine leaves is no longer
  read, though its ledgers stay on the disk.
  Mycelium never shares `tmp/`, and leaves out a `target`, a
  `node_modules` or a hidden folder at any depth by name; the
  cargo source also takes a build folder of another name, by its
  `.rustc_info.json` or cargo's `CACHEDIR.TAG`, which a shared folder
  could hold, and that is left so, since the next build makes again what
  it takes. A hypha a live session works on keeps all it left beside
  `tmp/`, and in
  `tmp/` what it wrote within two days awake, or its source's
  `live_temp_keeps` where that says another term: on 16 November a laptop's
  guard took 188 entries of a working session's `tmp/`, a script it wrote
  that evening among them. Past two days with nothing changed anywhere in
  it, however deep, a live hypha's `tmp/` entry goes by the same windows,
  unless a process works in it or it is or holds a `handover`, a
  repository (git, bare or not, jj, Mercurial, Sapling, Pijul, Subversion
  or Fossil), a link into the store, a folder or entry that can't be read
  or another filesystem mounted, at any depth, since the guard can't ask
  whether a clone's commits are on a remote. It's dated by each entry's
  later of its modification and change times, as an archive unpacked or
  a tree copied keeping its times carries old modification times but new
  inodes. One past 100,000 entries is kept, as it can't be read whole, and
  a survey reads a million entries of all live hyphae at most, keeping
  the rest for a later one. Each is read whole again just before it goes,
  as a pass can reach it hours after its survey. Two days unchanged isn't
  two days unread: the disk keeps no access times, so a lab only read is
  dated by its last change. When the sessions folder can't be read, every
  hypha is held to this rule. On 18 November
  hyphae's `tmp/` entries two days unwritten held 38 GB on one laptop, kept
  while their sessions lived. Its browser profiles at rest
  go as any hypha's do. A session lives while its process runs as the
  one that started then, told by its start ticks on Linux and by the
  second it noted on a Mac, or while a pi host's roster holds it, or
  while it is parked: an idle session ends its process, leaving a
  marker named for it that names its hypha, until a message or a key
  wakes it. On 10 December a guard took 2,511 entries a hypha
  had left beside its `tmp/` while its session was parked and no roster
  held it. A marker holds from the boot it was made in, as the
  harness reads one, since what would wake its session goes with the
  machine. One that names its boot, in `boot`, is this boot's where
  the name is the kernel's token for this boot, whenever the clock
  says the boot began; one that names none is this boot's where its file was written
  since the boot began. The boot's time is the wall clock less the
  time since boot, so a clock stepped forward by more than a park's
  age dates the boot after the marker, and a guard that judged every
  marker by its time then read as nobody's the hypha of a session the
  harness still held parked. While this boot's token can't be read, a
  marker that names one holds, and is counted among those that told
  less. One written since this boot that names another boot is let go
  and counted with them, since the clock went back or the harness
  reads another token than the guard. Either kind holds for a week
  awake from its writing, so a session parked and forgotten still ages
  out, and a machine asleep through the week wakes with its sessions
  as parked as it left them; a Mac's guard asks for no token and its
  boot is its clock's zero, so there the week alone ends one. Known
  and left: the week is counted on the wall clock, so a clock stepped
  forward by a week less a park's age still ends a park the harness
  holds. A marker that a fault of the moment keeps from being opened,
  the guard out of open files say, says nothing of itself: it holds
  whatever its time, until its week, and is counted with those that
  told less, as the harness's reading of a marker's boot leaves one
  untold. It holds the trees cut for its session; its hypha is held
  only where the session's own record reads. That record, kept from
  being read by the same fault, says nothing either, as an entry
  the folder won't list says nothing: no hypha is ruled out by the
  records that did read, so every scratch folder keeps what a
  worked-on one keeps and no tree is idle, for that survey
  (`workspaces::Session::all`). Each reader lists the folder at its
  own moment, and only the one that names the trees lived on has
  the log say so, by the folder and why, as of records that won't
  list; the others keep with no line. A guard that finds no folder
  of hyphae beside a record unread so says, for that survey, that
  the folder was lost, on an account that never made one too. A
  host's roster the same fault keeps from being read says nothing
  likewise, as does a folder of rosters that is there and won't
  list: a conversation whose host restarted lives by its roster
  alone, so no tree is idle or nobody's, any hypha may be worked
  on, every hypha going is lived on, and each tree a broker's
  record names is held, until the rosters read
  (`workspaces::hosted_in`). A broker's record unread so, or a
  folder of them that is there and won't list, may name any tree
  and a holder that runs: until they read no tree is nobody's, no
  tree's build is finished whatever its hypha or its branch says,
  and every build and store root keeps as one a live session works
  beside (`workspaces::held_trees`), which the same line of the log
  says by the records' folder: at the next survey it names that
  folder and, of each source's sessions' records, rosters and
  markers, the first unread, with why, and says of all alike that
  builds are kept as a live session's until it reads. A folder of either that is a link to one that
  is gone is there and won't list, and a file of either that a
  fault that stays keeps unread makes its folder read short by
  the file's name, where a torn one is left out. A snapshot such
  a record names is kept as any tree is. Known and left: a finished
  hypha's tree first found spent while the records don't read has
  its own pass then, which takes nothing, and its build waits for
  the disk's next upkeep once they read. So does the build of a
  tree taken up and left again within a stop whose looks read no
  record: found spent before the stop, it stays as found, where
  dropped every tree spent before would be walked again once the
  files read.
  The same fault at the
  folder's listing reads no marker at all, as does any that fails
  it, at its start or part way, a link to a folder that is gone
  among them. A listing so short reached no marker and says
  nothing of who is parked, and a parked session lives by its
  marker alone: a guard started while the folder wouldn't list,
  with no reading before it, read each as ended. So until the
  folder lists no tree is idle or nobody's, any hypha may be
  worked on, every hypha going is lived on and each tree a
  broker's record names is held (`workspaces::resting`), as with
  rosters that don't read, and the log's line of what won't read
  names the markers' folder and why where the source's sessions'
  records read, once, and once more at the survey after it lists.
  What a look found spent before such a reading stays as found
  through it, each tree still there: dropped, every tree nobody
  holds or an idle hypha lists read as ended anew once the folder
  listed, and was walked again for a listing that failed one look.
  A daemon keeps besides what its readings before held
  for as long as the listing fails, so the five minutes a woken
  session's hold lingers count from the first whole reading that
  finds its marker gone (`parks::Lingering`). Known and left: no
  week ends what is held so, and a fault that stays, a file where
  the folder goes say, holds until a hand mends it. A folder of
  markers, of sessions' records, of rosters, of brokers' records
  or of hyphae that lies past a link to one that is gone, as
  under a state folder kept on a volume that isn't mounted, is
  there as that link is and won't list (`parks::there`): read as
  no folder, it said nobody parked, no session living and no tree
  held. One under a folder that is there, or under none, is no
  folder still, since nothing tells that from a machine the
  harness never ran on. Known and left: a volume's mount point
  left standing empty while the volume isn't mounted is a folder
  that is there, so what lay under it reads as no folder. A
  roster, a session's record and a broker's record are opened as
  a marker is, once, through no link and waited on by nobody, and
  read no further than 4 MiB (`workspaces::whole`): a pipe left
  in any of the three folders stopped the guard at that step with
  nothing in its log. What stands there that is a link, to
  something or to nothing, a pipe, a socket, longer or unreadable
  says nothing anybody can read, so its folder reads short by the
  entry's name until a hand takes it away, under whatever name
  among the sessions' and the brokers' records, which are read
  by every name; a folder left there holds nothing, as before. What
  a marker holds
  is its hypha's scratch, the trees its hypha
  lists and the trees cut for its session, and it stays held five
  minutes past the first reading that finds the marker gone or its
  week ended, however long after the last that held it, since a survey
  may walk for an hour between the two and a step reads the markers
  for its look and again for each survey: a session woken clears its
  marker a moment before its record names its new process. The markers
  are read
  once for each survey and each look at who holds the trees, beside
  the processes, so the scratch and the trees are judged by one
  reading. A marker that can't be read as a JSON object or is past the
  64 KiB that are read, the folder of them where that can't be, one
  naming a hypha by no id or one there's no README of and one dated
  over an hour ahead keep no less than a guard that read none kept,
  nor does one listed that can't be looked at, or a listing that fails
  part way:
  each still holds the session it is named for, and with it the hypha
  that session's record names, the record being the one named for the
  session or saying it, and a hypha named by an id is held with a
  README or not, since one may be there by the time its scratch is
  walked; a survey's line in the journal counts such markers and names
  the first three. `src/parks.rs`
  holds the reading. Known and left: a session
  ended outright leaves no marker, so its hypha's scratch goes by the
  windows of a hypha nobody works on, whichever machine's sessions
  might yet take the hypha up; `disk-guard keeps` spares a folder
  until then.
  A hypha a carry took a session of to another machine keeps all it
  left beside `tmp/`, for as long as a mark of the carry stands in
  its scratch: a file whose name ends .going or .done.json, after
  the session's name or the hypha's, in this machine's folder of
  its `handover/`. The handover is shared between the machines
  holding a hypha, so a carry's marks stand on each, and only the
  machine a carry left has its hypha worked elsewhere: the folder
  read is the one named for this machine, by the name its mycelium
  node recorded, as a session names it, or by its hostname, as the
  node does, each by its first label in either case. The source's
  `machine` names that record; with none named, one that can't be
  read as a small file or names no machine, or a hostname that
  names none, a mark in any machine's folder holds, which keeps
  more and never less. Its `tmp/` goes as a hypha's nobody works on does:
  held as a live hypha's, the build roots in it would never go and
  each survey would read its old entries whole, for as long as a
  mark stands. A carried session writes its mark before it ends,
  and a survey reads the marks after the sessions, never before,
  so no survey finds a hypha between the two with neither; a pass
  asks the marks again of what a survey offered beside `tmp/`,
  just before it goes, by the names its survey read and by those
  the machine goes by then, since a node records a name at each
  start. A mark holds
  whatever its age and through any boot, since only whoever
  carried the session knows it came back or ended. A
  link or a folder by a mark's name is none, nor is a mark reached
  through a link where `handover/` or a machine's folder goes, and
  what can't be read holds: a folder of handovers or this
  machine's in it that won't list, and a mark listed that can't be
  looked at.
  A hypha that is over gives up its whole workspace, unless a carry
  from this machine left trees here that still stand. The done file
  its session wrote, in this machine's folder of the handover, names
  each tree by its path as that machine wrote it, under `~` within
  the home, and the node reads that file a day and more after the
  carry arrived to take those trees away: taken with the workspace
  first, it left them standing for good, a carry's to nothing. Such
  a hypha is read as one at work that a mark holds, so it keeps all
  it left beside `tmp/` and is counted with the held, until the
  trees go, by the node or by any hand, or the done file is
  fourteen days old. The mark alone would hold every hypha once
  carried for good, as nothing takes one away, and so would a tree
  the node leaves for good, as one a session came back to or one
  holding work nobody pushed: the node looks at a carry for a week,
  so a done file twice that old serves nothing. A tree is one that
  stands as a folder, through any link, outside the workspace by
  where both truly are: one inside goes with the workspace, which
  prunes it. A .going alone holds nothing of a hypha that is over,
  as it names no tree. A done file that won't read as one holds,
  for those fourteen days: over a mebibyte, where its writer allows
  sixty-four, no JSON object, `trees` unsaid or no list, a tree's
  `path` no text or relative, a tree that can't be looked at, or
  one under `~` where the guard knows no home. The home is the one
  the guard runs with, and known only where it's a folder of the
  account that owns the workspace, so a pass under another
  account's reads no tree under `~` as gone. A pass asks the same
  again of a workspace just before it goes, and says it kept for a
  tree that stands. The check named below holds the two keys read,
  `trees` and `path`, to the lines of the harness that write them.
  `src/carried.rs` holds the reading, and repeats the two endings
  mycelium's carry gives its marks and how its writers name a
  machine's folder; the check `disk-guard-reads-the-marks-a-carry-writes`
  holds certain lines of both sides to each other: the endings as
  mycelium's carry and a session give them, the handover folder's
  name, and the lines by which each side takes a machine's name to
  its first label. It reads text and runs nothing, so a writer that
  keeps those lines and files its marks another way passes it. An
  ending renamed is read beside the old one for as long as marks of
  the old may stand, which the check allows.
  Known and left: nothing takes a mark away when its session comes
  home or ends elsewhere,
  so a hypha once carried is held until its mark goes, and one is
  never removed by hand, since the share carries a removal to the
  machine that may yet read it. What the marks hold is counted, so
  scratch held for hyphae worked elsewhere is a class read from rows:
  a whole survey journals a `carried` line with how many hyphae the
  marks hold (`quests`), what those hold beside their `tmp/`
  (`bytes`), how many entries there no survey has sized as they
  stand (`unsized`, left out at none), how long before the survey
  the oldest mark was written (`oldest_seconds`, where a mark's file
  says) and `any_folder` where a source's machine couldn't be named,
  so a mark in any machine's folder held; `disk-guard journal` shows
  it as a row, held, carried. The line is written when it isn't what
  the guard last said, and once more,
  saying none, when the marks are gone: a mark stands for weeks and
  a survey comes many times a day. An entry is sized by when it
  itself last changed, which one look at it reads, so a held hypha
  costs a survey a listing of its workspace and a look at each entry
  beside `tmp/`; one of no known size is walked only by a whole
  survey for a disk no pass presses, since any other has a pass or
  a clear waiting on it, and is else counted as unsized; a write
  deeper than the entry shows once its size is walked again for its
  age. What an offer shares with a held hypha is sized as it was,
  the held being counted apart. A mark over fourteen days old is one
  nobody took away or one forgotten: the survey's own line counts
  them (`carried_old`) and names the first three by their paths
  (`carried_old_first`), and so with what couldn't be read
  (`carried_untold`, `carried_untold_first`), each left out at none,
  and is written for them, when they aren't what was last said,
  whatever else the survey has to say; the rest are named in no
  line, and `disk-guard journal --json` shows the paths. A mark's
  age is its file's, as whoever wrote or copied it left it: one
  dated ahead is never old. The guard removes none and tells nobody
  beyond its journal. A hypha
  that is over gives up
  its whole workspace, marks and all, unless its ledgers share it
  or a carry's trees stand, as above, so trees still standing when
  the done file is fourteen days old are held by nothing after, and
  a tree a carry left inside the workspace goes with it, unjudged
  for work since the carry; a done file is one a fenced command
  can write, so one may hold a finished workspace for fourteen
  days, or longer by a file dated ahead, or let one go; a tree's
  path is looked at on whatever mount it names, and a tree on a
  disk not mounted then reads as gone;
  a machine given a new name reads the marks of its earlier carries
  as another machine's once its node has started under it, so what
  those hyphae left goes by age, and a survey that couldn't tell the
  machine's name says it read every folder as its own only where a
  mark then held; what a
  carry lays on the machine it arrives at is held by nothing until
  its session lives there;
  and the trees of a carried hypha are held by nothing.
  A `store-roots` source names links a tool keeps to hold its builds from
  collection, as a development shell keeps its environment: those under
  its roots that Nix's indirect roots list and its pattern matches go once
  the place its pattern names has gone the source's window unwritten, six
  hours at most once the disk is nearly full, unless a process works in
  their tree. `src/plan.rs` holds the table.
- **Use.** Before and after it moves a target aside, the guard judges whether
  any process uses it: a build holding cargo's or rustc's locks, a process
  with a file, map or working directory beneath it, or build variables
  naming it. Busy stays; a target only sat in waits for critically full; a process
  it can't read keeps everything it might use, unless the system daemon
  vouches for it or it has exited since the scan, as most of a build's do
  within a second. A process whose stat or status is there and won't
  read is one it can't read, and holds a tree its broker's record
  names it for, where one whose stat is gone has ended; one whose
  start won't read is vouched for and found exited by its pid alone,
  the scan having no start to hold it to, so the system daemon is
  asked of it at every scan and no kept answer is taken for its own.
  The listing of processes lets its descriptor go before any is
  read, so a stat never goes without the one its listing held and a
  kernel thread or a zombie drops out; a mapped
  file's name is read as the bytes it is. An entry of Go's build cache
  isn't judged: Go trims it
  by age alone, and a process reading one keeps reading it once it's gone.
  Judging each cost two scans of every process.
- **Measuring.** A pass reclaims a batch, lets it settle and measures it,
  a routine one only as Pacing says. A
  group whose batches free under a tenth of what they predict, three times
  running, is left for the next group; a batch predicting under a gigabyte
  measures whatever is writing, so it counts no stall, though what it
  frees still teaches. A pass
  that falls short rests before the next, doubling from a minute to fifteen
  while filling, five when nearly full and one when critically full. One
  on a filling or nearly full disk that finds nothing left to clear, after
  one before it that found nothing too and whose rest ended at most the
  band's longest rest before, or whose survey's spacing did where that
  survey had begun as the rest ended, walking yet or walked, and held
  this pass off longer (one begun later, by another disk's survey while
  a hold kept this pass waiting, moves nothing), rests it until what
  frees a gigabyte of what its survey offered
  there, by each kind's learned share of its size, has idled into the
  band's windows, at least a minute and at most six hours
  (six too when less ever will, and offers of no size count for nothing),
  since what the band takes ripens by idle time alone and each survey
  reads the metadata of all it walks: on 1 December seven an hour apart
  read 9.3 to 13.5 GB apiece and freed 0.2 to 1.75 GB, and on 3 December
  ten in six hours on a nearly full disk read 104 GB. Counted from the
  rest's end alone, no pass followed in a row once a survey walked 75
  seconds, since twelve times that is the quarter hour: on 8 December
  surveys of five minutes came an hour apart, 17 of them reading 170 GB to
  free 7, and no disk was ever rested so. A worse band, or a
  forecast of one, ends that rest, and a forecast's pass starts none.
  Builds an owner
  left spent end that rest too, once a survey's spacing allows. The first
  rests a minute, as expiring generations or a build
  ending leaves garbage only the next pass can take, and one that couldn't
  ask the system daemon never counts, having lacked only its word. Nor does
  one that ran out while Nix's garbage is listed again or is to be, by this
  guard or by the system daemon it asked, whose collect answers `relisting`
  rather than `exhausted` then: that listing may name garbage the pass
  couldn't take, so it rests as any that fell short. On 7 December two
  passes a minute apart, made before the next listing was kept, rested a
  disk six hours. Five such passes in a row at most, though: the sixth
  counts, since a failed listing rests for hours with its ask standing,
  any account can keep one asked for, and a nearly full disk surveys at
  every pass. They are counted rather than told by the last rest's
  length, which a disk just out of a six-hour rest had already spent.
  The row begins again when a pass told of no listing empties a disk
  just out of an emptied rest, and with whatever drops its rest: a pass
  that reaches, is stopped or is cut by its length, a healthy reading.
  A restart forgets the count too, though it keeps an emptied rest. A
  disk emptied while told of a listing, or by the pass that ends a row,
  gets one pass a rest until then: a row begun again at every emptied
  rest would give an ask that stands, or one let go as its row ends,
  seven surveys a rest, where asks an account times now buy a row at
  every other rest. Once a listing has spared a pass, one that runs out
  told of none adds to the row too, as answers that alternate would
  else buy a survey between each two spared passes, eleven in a row. A
  pass that fell short otherwise neither adds to the row nor begins it
  again. A pass a listing spares is journalled and told `relisting`, not
  `exhausted`: the status doesn't say the disk has cleared all it may,
  and a nearly full disk's notice says its store is to be listed again
  and asks nothing of its owner, though a critically full one's still
  asks. Only a reach says so: any other pass that runs out says
  `exhausted`, a collect the system daemon answers `relisting` too, as
  no row ends that word for it. An emptied disk's status
  says it has cleared all it may for that rest, and the journal a `rest`
  line saying how long and whether it waits for what ripens. A worse band
  ends any rest. A restart forgets every rest but that one, which the
  guard saves by where the disk is mounted, with its length and band, so a
  guard started within it rests the disk for what's left, in the band it
  was given in so a worse band still ends it, and never for longer
  than the rest was, as a wall clock set back would have it: one
  restarted by a switch on 27 November walked every source again,
  reading 40 GB to find the same nothing. A disk
  that reads healthy ends that rest, saved too, so a restart never brings
  back a rest the guard had ended. One that kept things only for want of
  the system guard's word ends its rest as soon as the system guard
  answers again, once in a row, which any disk's upkeep in a step keeping
  so is enough to bring. A survey counts the
  blocks its candidates share once, for the first it measures, as trees
  cloned with their builds inside share them: what it predicts is what
  deleting them all frees, unless something it didn't measure shares them
  too. Counted per build, five builds sharing one copy predicted 194 GiB
  and freed 56.
- **Pacing.** A busy machine never stops a pass; deleting slowly is how it
  spares the machine. Btrfs frees what's unlinked only when it commits, and
  saves wait behind a commit carrying a big delete, which no I/O priority
  reaches. So upkeep and a pass on a filling disk rest after every 2,000
  unlinks for 30 seconds, past Btrfs's own commit, and longer while the
  guard's probe, a page beside its state synced once a second, comes back
  slow more than three times in two minutes, until two minutes pass
  without. Each item waits on that strain four minutes in all, then rests
  only its 30 seconds, since strain others make never ends for its
  waiting: one install of 40,000 files held a pass two hours on 16
  November. Before measuring, they wait for Btrfs's own commit rather than
  ask for one, since a commit asked for holds up every save on the disk. A
  pass reaching for room measures each batch, as it plans the next by what
  the last freed. A routine one takes all that's due whatever a measure
  says, so it measures once what it took predicts a gigabyte, under which
  a measure is of whoever else writes, or as it ends, and a command
  alone: on 13 December an upkeep took 285 temp folders in 1,257 seconds,
  632 of them resting and 569 settling 21 batches of 6 MiB each, with
  12,000 more folders offered, 1,326 of them due by the next pass's
  count. Small batches measured together count no
  stall and are taught as one batch is; a take that predicts a gigabyte
  by itself never joins them, so it stalls or teaches by its own
  measure, and a batch after them ends where they reach a gigabyte
  together, which it can pass by under a take, counted no stall. A
  disk becoming nearly full ends the resting. So does what a pass
  gives way to, since a guard's passes run one after another and its
  step does nothing else while one goes: another watched disk grown
  shorter of room than it was as the pass began and than the pass's
  own, one its step couldn't measure among them as last measured,
  since the pass measures each anew, and only one nothing has
  measured left out. A pass gives way to a disk its step couldn't
  measure the once: the step after runs no pass on a disk it can't
  measure either, and thaws by the band last measured, so until a
  step measures the disk no pass gives way to it again, and the
  pass's own disk is cleared meanwhile. For a pass short of nearly full, a writer frozen for a disk
  that was nearly full as the pass began and has room again, which a
  step thaws as it begins, before its surveys and passes; and, for a
  pass a writers' hold keeps from starting, a hold begun since. A
  pass looks for them at each look of a rest, before each thing it
  takes and after each batch; once found it rests no more, finishes
  the thing at hand as a stop would, and ends `stopped` before the
  next thing or the batch's measure, its line and its row in the
  journal (`gave_way`) naming the disk, the writer or the hold's
  file. The status keeps the same words with its last pass, and
  beside them which kind of thing it was in a word (`way`: `short`,
  `thaw`, `mark` or `call`), which the bar says in a few words of its
  own, since the phrase is as long as a sentence and for a thaw holds
  a name its writer chose. The two are one thing kept once, so
  neither is ever there without the other; a thaw keeps its writer's
  name as it is, and each that tells it quotes it its own way, the
  journal's line escaped and a notice as it names any writer. Only a
  pass that ended `stopped` holds one. So
  `disk-guard status` says them after how it ended, and the notice
  of a disk still short tells a pass that gave way as one: short of
  nearly full the guard coming back after what it gave way to, and
  from nearly full taking the disk up at its next pass, since no
  hold keeps a reach off there; by the disk as measured, and not
  the band a forecast aimed the pass in. That is the worse of the
  band the status holds the disk in and the worst the pass's own
  measures found, which the status keeps with its last pass
  (`measured`) and the journal with the pass's row. A step measures
  its disk before any pass of it, and every pass of the step is
  judged, rested and gives way by that one measure, as a hold is.
  Once a pass ends the status says its disk as the last measure the
  pass made found it, since a disk can fill or be cleared under
  one: said as the step found it, a disk had the room it had before
  its pass cleared it, and a writer was frozen at the step whose
  pass had brought its disk out of critically full, which that
  measure now spares it. The next step's measure moves from the
  band the pass left, and a step that can't measure the disk keeps
  what the pass left until one can, so the writer stays spared. A
  pass counts among its measures the one it
  begins by and the one after its last batch, so a pass that takes
  nothing still says what it found; a pass that is stopped, as one
  that gives way is, makes no measure after its last batch, since a
  stop waits for nothing, and says the worst of those before it. The
  pass's stands only until a
  step measures that disk again (`remeasured` in the status), since
  from then it is the older and a disk that eased under a hold was
  told for hours as the pass had found it. A step that can't measure
  the disk after one that did leaves the pass's the older, and a disk
  watched no longer counts as looked at, so nothing more is told of
  one unmounted nearly full. The notice's
  summary and urgency go by the same band, and so does whether the
  desktop is told of the pass at all: a reach a forecast aimed at
  nearly full on a disk that measures filling is the launcher's to
  show and is sent to no desktop. It
  asks nothing short of
  critically full and for help there, where «The guard stopped»
  sent its reader to the journal for as long as a hold kept the
  next pass off. The step after thaws first and passes on the disk worst off
  before the rest; what else it has due before its passes (a survey,
  a collection, a clear asked for, a producer's news, an ended
  tree's) still comes first, and a pass among them gives way in its
  turn. A clear somebody asked for finishes, resting no more, since
  its ask is spent by its pass however that ends, and heeds no hold;
  a stop that cuts it is no giving way, and its row names none.
  Beside another disk and a thaw a pass is as short of room as the
  worse of its aim and its disk, so the garbage's own pass on a
  nearly full disk, which aims as upkeep does, gives way to neither.
  A hold it heeds as the gate that would have kept it from starting
  judges: a reach, an upkeep and the garbage's own by the disk as
  measured, so a reach a forecast aims at nearly full on a disk
  still filling gives way to a hold begun since; an account's
  collect by the band it asked in; a producer's and an ended tree's
  whatever the band. A thaw is kept as it is
  made, since a step saves as it ends and a guard restarted in a
  pass would take its own thaw for one made by hand.
  An ended tree's pass that gave way leaves what it hadn't taken to
  upkeep's next survey. The garbage's own pass that gave way judged
  none of what it left, so it is due again and rests none; an
  account's collect, asked short of nearly full, that gave way and
  took no garbage answers waiting, as one a standing hold keeps
  from starting does, since its asker reads any other answer as the
  garbage taken; asked nearly full it goes on to its own files.
  `src/giving_way.rs` holds it.
  A guard measures its disks through one function it holds, the
  kernel's count unless `Guard::measure_with` hands it another: every
  band, each pass's own measure, what a pass asks of the other disks,
  the heartbeat's least and the status. That is how a case shows one
  disk of two growing short, which real writes can't, since two disks
  share one set of bars. A cargo source's budget, which can make
  upkeep due, and `disk-guard account` read the kernel's count
  themselves, and a beat keeps the measure it was made with.
  `src/daemon/steps.rs` holds it, and `src/filesystem.rs` its type.
  Passes on a nearly or critically full disk never
  rest, and ask for their commits. Either keeps the status file's
  heartbeat, resting or not: a step that blocks, such as a commit waited
  for, a command, a Nix deletion or the system daemon's answer, runs on a
  thread of its own while the pass beats, since the desktop calls a guard
  silent for two minutes dead. `src/pace.rs` holds it; `pacing` in the
  config sets the batch and the rest.
- **Length.** Each offer is judged against every process, so a pass is as
  long as what it was handed. Upkeep ends `unfinished` after 20 minutes,
  and a pass reaching for room in a band no worse than filling after two
  hours, the rest due at the next step, which surveys again and doesn't
  rest. The next reach on that disk in such a band is offered none of
  the files a cut one judged, so none judges the same two hours again;
  what reaches that waited, stalled or were stopped judged is offered
  again, and so is every command and garbage batch, whose names come
  back each round for other work. Garbage collected in between skips
  nothing. A reach that gets through its offers starts afresh, as does
  a reach at a worse band, which sees every offer and so never calls
  the disk exhausted over offers it wasn't shown, a reach that would
  be offered nothing, upkeep, and a disk measured healthy and not
  reaching on a forecast. What was
  judged lives only in memory, so a guard started again judges
  everything. One cut short teaches nothing of how
  long a pass takes, and its notice says it ran as long as a pass may.
  On 12 November a laptop's upkeep held a day and a half of
  entries, and on 23 November an account's reach judged 88,000 offers for
  15 hours, never offered what came after its survey. A pass for a nearly
  or critically full disk goes on to its target or its last offer, since
  a survey's walk there clears nothing while it runs. `ROUTINE_LONGEST`
  and `REACH_LONGEST` in `src/pass.rs` hold them.
- **Stopping.** A daemon takes its stop signal between steps, and a
  waiting stop ends a rest and starts no new command. A survey only
  reads, and its walks take minutes on a full home, so it asks as it
  walks whether a stop waits and ends there. Its step then takes
  nothing, since a checkout it never reached would look gone. One held a
  switch's stop for 35 s before. A step that doesn't ask is left mid-way
  once a stop has waited 250 ms (`leave_when_held_up` in
  `src/serve.rs`), leaving room under systemd's kill at 3 s for the
  kernel to close its fanotify groups, 0.5 s for 226 and over 2 s for
  the 1,024 it may hold. Leaving is
  as safe as the kill, since state is written beside and renamed into
  place.
- **Removal.** Everything is reached through directories opened beneath the
  source's root, never through a symlink, another filesystem or `..`. A
  target is renamed into a trash beside it, judged again, then emptied; a
  disk too full to rename deletes in place. Emptying goes through no
  mount either, by `openat2`'s word on Linux: a folder of this filesystem
  bound into what's emptied has its device, and was emptied through, as a
  home bound into a root that a command run as root left in scratch would
  have been. A trash holding what the account may not remove, root's
  files in a folder of root's, as such a command leaves in a build or a
  hypha's scratch, is handed to the system daemon, which empties as root
  every trash left in a folder its asker owns, reached by a path with no
  link on it, one folder at a time: what lies in a folder is its owner's
  to move or rename already, so root removes nothing its asker couldn't
  have put out of reach. On 9 December two finished hyphae's scratch had
  been kept so for 304 passes. It hears a hand-over only from a process
  in the account's guard's own unit, by the control group /proc gives
  for the peer the kernel named (`guards` in `src/serve.rs`): the socket
  is open to every process of the account, one run fenced among them,
  which root's reach would let past its fence. It tries each trash, says
  the first failure, and says in the machine's journal who handed what
  over, how many trashes went and in how long, or why none did, the
  folder quoted since any process of the account may name one; the
  account's guard says why a hand-over was refused. A trash an earlier
  pass left in a build goes with the next that takes the build, as one
  left in scratch does. With no system daemon answering, or on a
  Mac, it's kept and says why. Each step is in the journal,
  stamped when it was done rather than when its pass began, since a pass
  can run for hours, and a guard starting after a crash empties what was
  begun. A path that isn't UTF-8, as a folder unpacked from an old
  archive is named, is journalled as text with U+FFFD where it isn't,
  as every reader shows it, and its bytes exactly beside it under the
  key and `_raw` (`path_raw`, `root_raw`, `target_raw`). The guard
  reads a begin's and an action's again to find what it began; the
  others are for a person reading the journal, and bytes out of
  shape name no path at all. The journal is read for what was begun
  a line at a time, a byte that isn't UTF-8 costing its own line at
  most, as a line a power cut tore can end inside a character. A
  line holding such a byte says nothing even when it is whole: the
  guard writes none, and read with U+FFFD there it began or ended
  another folder's. A line written after one a power cut or a full
  disk tore starts on a line of its own; joined to it the two said
  nothing, and a `begin` so lost left what it moved aside for no
  guard to find. `disk-guard journal` reads the lines the same way
  (`journal::lines`), a whole line holding such a byte left out with
  the torn: read as text, one such byte had it refuse the account's
  whole journal. What the guard last cleared is read from the
  journal's end through the same lines: read with U+FFFD, such a
  line told the status of a folder cleared that never was. The
  status file tells such a path as the text alone where nothing
  reads it back: a thing cleared, a disk, a frozen writer's disk. A
  holder is read back, by `disk-guard status` to mark what's kept
  and by the desktop to keep or clear it, so it tells its bytes too,
  as `path_raw` beside `path`: read by the text alone it is another
  folder's name, and a keep or a clear meant for it lands on a
  sibling so named or on nothing. The command line takes such a
  folder by its name wherever it reads a path; the shared argument
  reader refuses an argument that isn't UTF-8, so the guard hands it
  the kept form and reads it back where a path is meant, and any
  other word so given is refused as it was. The files the guard
  reads again keep it exactly, as a NUL, which no path holds, then
  its bytes with each that isn't text, and each `%`, as `%` and two
  hex digits, and a path that is UTF-8 as it always was: its memory,
  what uses each source, its answers, the ledger, the keeps, an ask
  to clear and the survey kept for `plan` (`src/state/paths.rs`). A
  guard from before reads such a key as a path that names nothing,
  so after a rollback to one a keep or a scratch folder's last open
  made for such a folder protects it no longer, with no word. A
  text opened by a NUL that the guard never wrote, as only a hand
  could leave, is read as the path it spells, which names nothing,
  rather than as the path another text keeps.
  The sizes and the marks' targets leave such a path out, which
  costs a walk. Serde refuses such a
  path: the journal's line panicked on it, stopping the guard at
  every pass that came to it, and one holder, one entry of a hypha's
  `tmp/` or one checkout so named refused its whole file at every
  save, so a status stood unwritten while its disk filled and a
  guard started again forgot the opens heard since the last file
  that saved. What the two daemons ask each other keeps such a
  path as the files do: refused there, one process the account
  can't read itself, sitting in such a folder or holding such a file
  open, failed the machine's whole answer, so the account's guard
  kept every candidate while that process lived,
  and a disk mounted by such a name failed the heartbeat for every
  disk. For the moments of a switch that one daemon is from before,
  the ask about processes sends it no such path, since it reads one
  as naming nothing and a process sitting in such a folder as
  touching none of the account's files: the asker says it reads such
  a path (`raw`), a daemon from before refuses the word and is asked
  again without it and never with such a root, the pass's line saying
  the daemon is older, and an asker that didn't say it is refused an
  answer holding one. The heartbeat, a footprint, a collect and a
  trash handed over send one as it is: misread, it names a disk the daemon collects nothing
  on and a folder holding nothing. `disk-guard
  journal` shows the account's guard and the machine's together, by time,
  each line saying whose: the machine's guard owns the store and what lies
  outside every home, so the account's alone never said where most of a
  disk's room went. A pass's line says the watched disk it ran on
  (`disk`), by where it is mounted, as its start's `path` and the
  status name it, and when it began (`began`), the moment its start's
  line says: `disk-guard journal` names the disk, tells the pass from
  then and cuts by it where `--since` is asked, and the log and the
  status's last pass tell it from then too. Its `at` is its step's
  time, the same for every pass of the step, and a step's second disk
  begins only once the first one's pass is over. A
  row from before either says neither. It says what set it going (`reach`,
  `upkeep`, `garbage`, `producers`, `clear` or `collect`), how many things
  it was handed, how many of those its windows made due and it judged,
  each once, taken, kept or failed, and how long the survey that offered
  them took, which its own seconds leave out, or null when none did. Each
  pass a survey served carries its seconds, so passes at one time and the
  same seconds shared one walk. It says too what it read from disk
  (`read`) and what its survey did (`survey_read`), from Linux's count for
  the thread each ran on, or null on a Mac; what a pass hands a thread of
  its own, a command, a Nix delete or an ask of the system daemon, isn't
  counted, nor are the git commands a survey runs. So it says as well
  what the whole guard read while it ran (`whole_read`), from Linux's
  count for the process: every thread of it, and each command it ran
  and had waited for by the pass's end, a Nix delete among them. On 9
  December three collects said they read 6 MB where their deletes read
  8 GB. A pass says where its seconds went beside its takes: how long
  its pacer rested (`rested`), after each batch of unlinks and on while
  the disk was strained, and how long it waited to settle before
  measuring and how many times (`settled`, `batches`), which for a pass
  that can wait is the filesystem's own commit, half a minute a time.
  On 11 December a healthy laptop's pass took one install in 568
  seconds and nothing said which held them. It says what its pacer
  did, so a pace is judged from the rows: how many rests it took
  (`rests`) over how many unlinks (`unlinks`), how long of its resting
  it waited on a strained disk past each rest's own length
  (`strained`), and the middle and the slowest of its probe's syncs
  in seconds (`sync_middle`, `sync_worst`), all three null where no
  sync answered, since only a sync feels strain: a guard probes only
  the disk its state lies on, and never on a Mac. A rest a hurry or a
  stop ended at its first look is no rest, and an even count's middle
  is the slower of its two. On 13 December an upkeep rested 1,142 of
  its 1,252 seconds,
  and nothing said whether that was its 30 seconds 38 times or strain.
  What a pass freed is what
  it measured, so the listed size of what it took since it last
  measured and ended before measuring, stopped or failing as it
  settled, is `unmeasured`:
  that pass was stopped as it settled and said it freed nothing. Only
  takes that finished count there: one a stop cut part way is kept, and
  no size is listed for what it had taken. Its line in the log and its
  row in `disk-guard journal` say the same, the rest, what its pacer
  did and the settling once the two come to a second, and the row
  what went unmeasured first, ahead of its disk, and what its pacer
  did last, since a terminal cuts a row at its end: said after the
  disk, eighty cells cut it short. The row says it in two words
  (`650.3 MiB unmeasured;`), which fit what a table leaves its last
  column at eighty cells in any band, with the disk after them while
  there is room. A command lists no size, so one
  stopped as its own measure settles still reads as having taken
  nothing.
  A pass says how many of its offers its windows made due as it last
  planned (`due`), and the row of one its length cut how many of those
  are left, so what still waits reads off the rows: on 13 December an
  upkeep offered 12,832 dead folders judged 434, and nothing said how
  many were due. A read is what a walk
  pulled from the disk past the cache, so walks running at once split
  one cost by which came first. The walks no pass takes, measuring what
  holds the disks, marking the builds, and a survey for a clear,
  producers or an ended tree that ran no pass, each journal a `walk`
  line saying which, its seconds and what it read, though marks that
  walked no root journal none; the machine guard's listing of the
  store's garbage and its dedupe of the store read too, and journal no
  read yet. On 25 November the account's guard read
  15.4 GB of the disk in 24 minutes, and no line said which walk it was.
  A pass journals a `start` line too, once, as its survey begins, or its
  judging when another disk's survey served it, with its disk, band and
  what set it going: on 6 December one surveyed and judged for 18
  minutes, and nothing said it was at work until it ended. It's sorted
  by its step's time, as its pass line is, and its `began` says when it
  truly began, as `disk-guard journal` does. One with no pass line after
  it was cut short, its survey failed (the keeps unreadable, or
  `/proc/stat` or the processes not read), or its disk needed no pass
  once surveyed. A survey for a clear, producers or an ended tree whose
  start has no pass line after it, its disk offering nothing, running
  no pass or not saying its room, journals its walk at its step's time,
  after its start, so a
  start with neither there was cut short, its survey failed, or the
  walk's write failed on a full disk. One that told no start, its
  folders on no disk watched, journals no walk either. A survey whose
  start is on one disk and whose pass ran on another journals both, and
  the pass's `surveyed` and `survey_read` are the walk's own seconds
  and read again, not a second walk. A whole survey for the passes
  journals a `survey` line as well, where it walked a root or can tell
  of a read, and at a guard's first where it has a kept survey to count
  from (`sized_unkept`, above): how many roots it walked for builds
  (`walked`), how many
  folders under them it spared (`spared`), what those walks read
  (`walk_read`) and what each source read beside them, by name
  (`reads`), a source that read nothing left out, and how many hyphae
  the markers of parked sessions held as worked on (`parked`) and how
  many markers told less than one should (`parked_untold`), with the
  first three of them (`parked_untold_first`), each left out at none.
  It's written too for a carry's mark over fourteen days old or one
  unread (`carried_old`, `carried_untold` and the first three of
  each), when those aren't what was last said, and a `carried` line
  beside it says what the marks hold (workspaces, above).
  On 8 December a
  survey read 10 GB and no line said of what. A producer whose news its survey
  offered nothing, its folder gone, no folder, kept or holding a keep,
  keeps what it heard but is heard again only an hour on, as after a
  run; else each minute's look would survey it again for nothing. A
  keep counts against the folder its command runs in, on it, around it
  or inside it, since the command takes what it likes there: held
  against the name its offer goes by, a keep stopped no command. A
  producer that sets `leaves_files` says its command takes none of its
  folder's files, and no keep holds it: a Mac's snapshot thinning names
  the whole disk, which holds every keep, so any keep stopped it. A
  guard from before the key refuses a configuration that sets it, so
  going back means the package and its configuration together. A
  producer's `path` is so what a keep holds it by as well as the disk
  it frees: one written with a broad `path` to name its disk stops for
  any keep beneath it until it sets `leaves_files` or names the folder
  it clears. A `path` named through a link is offered where it lives,
  as a keep names its own folder: a pass refuses to open a link, so
  such a command was offered and then failed at every pass. What's
  offered that is itself a link, as a store root a tool keeps in a
  tree is, is judged where it lies as well as where it points:
  judged resolved alone it lay in the store, where no keep on its
  tree reaches, so a kept tree lost the roots of its shells. A
  command's folder is never offered as a link, and a pass judges the
  name its configuration gives it only where that points. podman's
  prunes take images and build cache and never a volume, so a keep
  inside its storage's `volumes` holds neither, and
  one anywhere else in the storage, on it or around it holds both.
  Which keeps hold a command is told by what its offer is, a
  producer's or podman's, never by its name: podman's second prune
  goes by its source's name with `:unused` after it, so a
  configuration that names another source so is refused, the two
  sharing when each last ran and what is said of each. A producer
  or podman source named `garbage` is refused the same way, since
  the store's collection is a command by that name, and one whose
  name holds a `/` or a `#`, since where its clear took from is read
  back out of its candidate's name. A source given another name is
  another to the guard's memory, which keeps when each last ran, what
  it watched said then and why it rests by the source's name: renamed,
  its command runs once at the next pass that offers it, whatever its
  `every` says. What a pass keeps of a candidate (the action it takes,
  its delete's root, the keeps judged as the pass reaches it, what
  this round tried and what a cut reach skips) is kept by its path and
  its kind (`plan::Key`), never by the path alone: an entry may lie at
  a command's very name. The
  guard's log says a rest, naming its path and why as the survey found
  it, the keep that held it or what its folder was, and again when
  why changes, and `unrun_why` in its memory keeps what it last said.
  Why is the survey's own word, noted as it reads the folder: read
  from the folder afterwards, one gone at the survey and back since
  was said to be on a disk unknown. A whole survey that offers a
  command nothing, podman's prunes included, logs why the same way,
  `held by the keep on` with the folder kept, or `held by 3 keeps,
  first the one on` with the first by name of those that hold it, the
  count before the name so no folder's name can say it, or what its
  folder was, and
  keeps it as `unrun_why` without resting the command; a plan's survey
  says nothing. The status tells `unrun_why` as `wont_run`, and
  `disk-guard status` says it under `won't run`, for as long as the
  memory holds it: the log says it once, and a person asking why a
  command never runs reads the status. A keep's hold is judged again
  for the status whenever the keeps file or what the memory says of
  that command changes, since a keep is let go between surveys hours
  apart: a
  command no keep holds any more says so, and that it waits for its
  next survey, which alone runs it, and one another holds names that
  one. The keeps are read and resolved only then, a status being made
  three times a step and a kept folder's mount able to hang, and not
  at all while no keep is said to hold a command; keeps that won't
  read, or a command's folder that won't resolve, leave the memory's
  word, which is no answer, so it is judged again a minute on, and
  twice as long on after each try in a row that can't, up to half an
  hour, since a mount that fails only by timing out stalls the step
  that tries it; a wall clock set back counts that span again from
  the step that finds it so. Each
  survey that says why a command is unoffered drops what the status
  last told, having judged the keeps against the folders as they
  resolve now: one that found the hold the memory had already changed
  neither memory nor keeps, and what was told from a link that
  pointed elsewhere stood past it. A hold that couldn't be judged is
  left as it stands, what's told of it being the memory's word, which
  such a survey leaves: tried at every survey's step, a folder on a
  mount that fails by timing out stalled each one, and stood twice as
  long after each however little of its span it had waited. A kept
  folder's name is said
  on one line that names it alone, since a person names it and the
  log and a terminal show it: a backslash doubled, and escaped each
  byte that isn't UTF-8, as `\xe9`, and each character the terminal
  kit wouldn't draw as it is, by the kit's own word of which: a
  control, a mark that turns text about or breaks its line, or one
  that draws nothing, as a zero-width space, which `status` dropped,
  so two kept folders read as one name, and a blank that ends the
  name, as `\u{20}`, which `status` dropped as the end of its line. A status file is read by
  every account, so a kept folder that holds a command is named to
  all of them, knowingly: its holders name folders already, and a
  kept one's reason with it. The next whole or producers' survey to offer a
  command drops what was said of it and its rest, whether or not a
  pass runs it, and a whole survey drops what it no longer finds so
  of any command: a keep let go and the folder gone since, it says
  the folder, not the keep. The rest
  ends so, or with a run by any pass, and goes with a
  producer the configuration names no longer. One a pass left untried,
  stopped, given way or failed, or on a disk not yet watched, was
  offered, so it isn't rested and the next minute runs it. One with no
  `every`, run only from a filling band, has no window on a producers'
  pass, planned as healthy upkeep, so its news sets none off: the whole
  survey of a filling disk reads its news for itself and runs it. A
  command its pass came to counts as run though it never started, its
  folder gone since the survey or the guard stopped as it began, and
  its news is spent. Reading what producers watch comes before any
  start, so a step held there journals nothing.
  Judged reads beside the line's end: a pass
  that ended `exhausted` having judged none had nothing due, and one that
  judged some and freed nothing kept or failed all it judged, which its
  action lines tell apart. A reach that ended `reached` having judged none
  was at its target already, and a stopped or failed pass may end before
  judging any. In the day to 03:00 on 21 November, half the passes freed
  nothing, and their lines couldn't say which. Offered is what that pass
  was handed, so it differs by why: a clear is handed what its ask holds
  that a clear takes; garbage alone, its batches, but beside another
  disk's survey every offer on the store's disk; and an image's own pass,
  its builds less those a disk reaching for room tried earlier in the
  step. A reach's band is the band it reaches for, so a forecast reach
  on a healthy disk reads `filling`. A survey's seconds take in the system
  daemon's answer, up to ten seconds a try, and the git and
  finished-predicate commands as well as the walk, so a jump of about ten
  seconds is likelier a wait than a slow walk. A garbage pass after a
  survey counts as the routine, so it puts off every disk's next
  six-hourly `upkeep`; one alone judges no build and puts off none. The
  table shows what set a pass going; `--json` gives the counts and its
  survey's seconds. `upkeep` covers every trigger of the routine, among
  them its own retries: ten minutes after one that kept what only an
  unheard system daemon could vouch for, though not after a second in a
  row, judged once a step for every disk, and at the next spare step
  after one left unfinished, each once a survey's spacing has ended, as
  the builds budget's hourly upkeep waits too. An upkeep made due for a reason of its own
  gets its own retry. A producers' or clear's survey that offers nothing
  makes no pass, so its walk leaves no seconds. Any account may pass
  through the machine's state folder to its journal but not list it, and
  every other file there is saved as root's alone.
- **Replaced builds.** The account's guard marks every target's `deps` with
  fanotify and keeps when each artifact was last opened in `uses.json`, since
  under noatime nothing on disk says. A save writes only what changed
  since the last, as a line of `uses.changed.jsonl` beside it, and not a
  byte where nothing did: the whole was written at every save, 8 MB
  after every pass and every five minutes, two thirds of what a
  workstation's guard wrote on 11 December. The whole is written again
  once the lines pass a quarter of its size or the oldest has waited six
  hours, so a guard from before the lines were kept, which reads the
  whole alone, forgets at most six hours of opens. Opens are all it may
  forget: a change that stops a folder counting as watched, or moves
  since when it was, is written whole by the save that finds it, the
  next, five minutes on at most while saves land, since a guard that
  read the folder as still watched would take a build nothing heard as
  unopened. A line that says such a change, as a guard from before that
  rule could leave, owes the whole as it is read, and that is said. A
  whole is numbered, and the lines name the whole they were
  made since: lines beside another whole are left unread, and a line
  torn as it was written, or a file that doesn't end with a line's end,
  is read as far as it's sound, with one line said in the log and the
  whole written at the next save, never a reason not to start. Lines
  that name a whole before the one kept are said nowhere: that whole
  holds them, as where it landed between a command's two reads. The
  lines' file is begun beside itself and moved into place, so none ever
  stands without its first line; where it can't be begun that is said
  once, and again where the reason changes, each change is written
  whole until it can, and that it could again is said once. Both are
  said in one guard's life: one started while it can't be begun says
  so again, and one started after says nothing of it. It marks each
  hypha's `tmp/` and the
  folders right in it too, then each hypha's own folder and the folders
  right in it, filing what opens there under the entry a survey offers, so
  a script a timer runs, or a lab's run from a session elsewhere, is dated
  by its runs, not only its writes. An open deeper than those folders came
  through a build's mark, so it dates that build as well. A group per
  Btrfs subvolume is needed, up to half of what the account may hold (the
  machine module raises that to 2,048), and
  scratch claims groups only within half of the watch's, so builds keep the
  rest. Hyphae claim them newest first across every workspaces root, each
  dated by the newest entry right in its `tmp/`, since the folder's own
  time moves when the guard removes an idle entry there; a folder left
  unmarked is dated by its writes. A replaced build is an older build
  beside a newer one: of its crate, for a library, or of its unit, for an
  executable, which is its package and target as its fingerprint names
  them, so a binary and its tests, or two packages' tests of one name,
  never replace each other. An executable with no fingerprint is never
  offered. Once a disk is filling, one goes once nothing has opened it for
  a day and an hour. In a `cargo` source given a budget, an executable a
  newer build of its own variant replaced goes, whatever the band, once
  this guard has heard its `deps` for an awake hour and nothing opened it
  in that hour: on 18 November a gate's build held 28 GiB of test binaries
  a newer build had replaced, nearly all one to six hours old, and filled
  its disk hours later. The variant is the compiler, features, target,
  profile and mode, kind, flags and config its fingerprint names, so there a
  test built two ways keeps each way's newest. In a budget a library never
  goes by the hour: on 19 November 12 of the 35 units built three or more
  times here held live builds differing only in how a dependency was
  built, which nothing tells from a replacement, and every crate above a
  library builds from it, where a live executable so taken costs only the
  link its next run makes. A pinned snapshot's older builds, of either
  kind, go an hour unused. A filesystem unmounted and mounted again loses
  every mark under it with nothing said, and its folders keep their ids
  and handles: on 10 December an ext4 image so mounted on Linux 6.18 kept
  its filesystem id, its folder's handle and the mount id a kernel gives
  again, took a new one of the ids it gives no mount twice, and a mark
  that heard an open before heard none after. So the guard knows a mark
  by the mount it was made through as well, by that id (Linux 6.8 on; a
  kernel that answers without one is said once, and there a remount
  passes as heard throughout), and the handle it holds for a folder
  carries it, so every comparison of two covers the mount. A build in a
  folder reached through another mount than its mark is read as unwatched
  at once, the hour's walk not waited for; the walk marks it again, says
  how many folders were mounted again and names the first, and they are
  heard, and watched, only from then. A folder marked by two paths is
  remembered by each, so a remount under either is seen. The cost is
  taken knowingly: each real remount starts a folder's watching anew, so
  the replaced builds in an image let go by night wait their day and an
  hour, or three days, from the next mark, and the let-go unmounts only
  an image worth trimming. A guard started again between a remount and
  the next walk holds no mark to compare and keeps what was watched
  before, so what was opened between the two, an hour at most, went
  unheard, and a build opened only then is taken as unopened.
  A build with a file cargo shares with its
  profile, as the binary a person runs is, never goes, since taking it
  frees nothing. Each goes
  with cargo's locks held, and only while no process works in its target
  by its cwd, files, executable or maps, and no builder sits in its
  checkout or names it, since a cargo starting up holds no lock yet; a
  build running there keeps them all until it ends. A
  shell or editor that only sits there keeps nothing, since nothing builds
  from an older build. A `deps` never watched dates nothing. Each pass that
  took any journals a `replaced` line per target, saying how many went and
  their bytes. The marks come hourly, but walk a cargo root for its
  targets only once its stamp, read as a size's is, moved since the last
  walk of it, a survey's or their own, or that walk is a day old;
  otherwise they mark again every target that walk found. A root whose
  stamp moved is walked only into the folders straight under it whose
  own stamp moved since a walk kept what they held; the rest keep the
  targets that walk found, and the journal's walk line says how many
  were spared. A survey walks each root so too, and the marks and the
  surveys go on from each other's walks: what a spared folder held, its
  targets and its installs, is offered only where a walk would find it
  still, each asked again as the walk asks (a folder that is a target
  or an install yet, reached through no link, with every folder from
  the root down on its parent's filesystem or a subvolume a walk goes
  into, so a mount made over one since offers nothing), since a stamp
  reads two levels down and a walk goes deeper; a target's checkout is
  read afresh. A folder a walk couldn't list all of, three levels down
  or anywhere, has its tree walked again by the next walk, and its
  root at the marks' next hour, so what lies past a failed read is
  looked for again rather than taken as nothing for a day. Once two
  walks in a row miss the same folders the tree is kept as any other:
  one that reads at no walk, as another account's inside a work tree,
  would have every survey read its tree whole for good. A failure
  that passes, struck at the same folder two walks running, settles
  its tree so too, until the tree's day comes. The journal's `survey`
  line counts the folders its walks couldn't list and names the
  first three. On 8 December the marks spared all
  but the 23 trees at work, while 17 surveys still walked about 1,700
  trees each, reading 170 GB. A folder kept a day is walked again
  though its stamp holds, a tenth of those kept under its root a walk
  at most, oldest first, as a tenth of the sizes are: every folder a
  survey walked turns a day old together. One kept a day and ten hours
  is walked by the next walk whatever share that makes: the hourly
  marks take their tenth an hour of the roots they walk, cargo's, so
  on Linux none there grows that old, while a root of installs has no
  marks, nor has a Mac, and surveys six hours apart would leave the
  last tenth two days more. It was six hours while each
  survey walked them all anyway; walked for their age alone, that would
  be four walks of everything a day. A survey spares a folder only an
  hour from its last walk under a root on a disk that is nearly full
  or worse, or on an image such a disk gets its blocks back from, as
  the marks walked every tree hourly before any was spared. Asked of
  the worst band of any disk, one small disk that sits nearly full
  had every survey walk every folder an hour old on every disk
  (`src/daemon/short.rs`). A pass a forecast sends above filling for a
  disk still in that band surveys with a day's sparing. On a calm
  disk, one no pass reaches past filling for, a folder whose stamp
  moved waits until its walk is six hours old, for a survey and for
  the marks alike: a folder at work moves at every look, and on 9
  December the scratch of 40 hyphae at work, two checkouts and a work
  tree were walked whole by every survey and every hour's marks, 1 to
  1.7 GB a walk. Six hours is the soonest a band up to filling takes
  what a walk finds that isn't spent, a build nobody uses; what is
  spent sooner, as a pinned snapshot's build an hour unused, is found
  that much later. Its root matches no stamp meanwhile, so the marks
  come back hourly, and what its last walk kept is marked and offered
  as any spared folder's is. A source held to a budget never waits so,
  since a budget takes a build minutes old in any band, nor a folder a
  walk couldn't list all of, nor a survey of a part. A build
  no walk has found is one the pass such a disk needs can't take, and
  the survey of the pass that goes as a disk turns nearly full in a
  hold finds it itself, where the marks' own walk waits a step. A walk that spared any
  is dated by the oldest walk it reused, so the marks go on walking
  the root while a folder in it waits its turn. A work tree cut or taken moves its
  root's stamp each hour, and on 29 and 30 November each hourly walk of
  every tree read 7.1 to 8.6 GiB. A walk a stop
  cut short is kept by neither. What's kept is saved in `marks.json`,
  so a guard started again marks at once from it rather than walking
  every root, which read 7 GB at each switch on 3 December; one kept
  by a guard from before the surveys spared folders names no installs,
  so each folder is walked once more. It's
  written only when it changed, and a walk whose paths aren't text,
  which JSON can't hold, is left out and walked again. A
  target made deeper than the stamp reads, as a crate's own target three
  levels into a work tree is, waits for its folder's walk, the first
  to come a day to a day and ten hours on, or an hour where its disk
  is nearly full, its
  builds keeping the hour meanwhile and no survey offering it. On 27 November three
  hourly marking walks read about 12.7 GB each, the roots a survey had
  just walked. `src/marks.rs` holds it.
- **Freezing.** Once critically full with nothing left to take, the account's guard
  freezes the process that wrote more than half of the last minute's writes,
  at a mebibyte a second or more, with a file open on that disk: it and its
  descendants move into a scope of their own, which is frozen. The
  scope is described by the writer's name, quoted, since a process
  names itself and `systemctl status` draws what it is told. A
  writer is one whatever bytes it names itself in: a name that isn't
  UTF-8 is read with one U+FFFD for each character cut short, as a
  name the kernel cut inside one ends, and for each byte that begins
  none, where reading it as text left its process unseen, never named
  and never frozen. Its
  control group is read the same way, since the guard only asks a
  group whether it starts, ends or holds plain words, so a writer in a
  group that isn't text is frozen as any other. A step that can't list
  who runs, or can't read a file that is there of one that does (its
  stat or what it wrote), takes nobody for gone, since its
  process may write still: who was seen stands, none is frozen at that
  step, and the guard says so as a warning: as the outage begins,
  again a day on by the wall's clock with how many steps went unread,
  and once, plainly, when who writes has read on for a minute from the
  first read after a failure, with how many did and since when. A
  read between two failures ends no outage, since with descriptors
  short a read fails at one step and not at the next, and neither does
  one read long after a failure, since tries come a minute apart where
  only a look reads. The status says since when who writes is unread,
  why as the journal last said it, and whether this guard freezes
  (`writers_unread`), for as long as the outage lasts, and
  `disk-guard status` says it as a warning: a step that can't read
  them freezes no writer, or on a guard that freezes nobody names the
  writers it last saw. A guard only starting drops what the last one
  said of it. With every disk healthy
  nobody is sampled, so an outage ends there and says so. The look
  for what a freeze left behind tells its own failure the same way,
  until who runs has read on for a minute at its looks and the steps'
  samples, or nothing is left behind to look for,
  whatever file fails meanwhile, since with descriptors
  short that is another at each look. A group that won't read fails no
  sample: a process can nest its own group until the kernel refuses
  to tell a path that long, and would so end every freeze while it
  lived, so it is counted with no group known, which nothing
  freezes. A process whose stat or writes are refused is another
  account's, or one `/proc` is mounted to hide, and is left out as none
  of this guard's to sample. Known and left: a process of the account's
  own that makes itself undumpable refuses its files as another
  account's does, which is routine, so failing a sample for it would
  end every freeze: it is never named or frozen, one the guard
  remembered is forgotten as one gone, and what it writes is
  outside the whole another writer is judged against, so a lesser
  writer can be judged to have written more than half. A freeze
  systemd cancels is asked for again, as systemd may cancel one while a
  writer just moved in settles. A freeze given up on counts as frozen
  while systemd says the scope is freezing, as one slower than the guard
  waits for a reply still lands. Otherwise it's thawed, so the writer
  isn't left stopped with nothing saying so, and a minute on, the writer
  it left in its scope is frozen there, by its pid and start, a guard
  restarted meanwhile included. The writer is saved as one a freeze may
  leave before systemd is asked, unflushed, so a flush behind the
  runaway's writes doesn't put off the freeze, and a save the full disk
  refuses doesn't stop it. A guard a switch stops mid-freeze thus
  leaves the next one a record: a minute on, one its scope calls frozen
  is taken as frozen, and thawed as a writer found with no record is,
  once every disk it has a file open on has room, rather than
  left stopped with nothing ever thawing it. A guard out of open files
  can't list such a writer's files, or say which disk one lies on:
  where a fault of the moment keeps it from them, none it read is on
  a disk still short and a disk watched is short, the writer stays
  frozen where it is until they read, which the log warns of as it
  begins and a day on (`unrecorded::holds_on`), and its files are
  asked for again a minute on, not at each step; read as having none
  open, it was thawed onto the disk it was frozen for. With room on
  every disk watched it is thawed, wherever the file lies. Known and
  left: a file whose own filesystem answers so for good holds its
  writer for as long as a watched disk is short, until its owner
  thaws it; and the line keeps the fault the hold began with for its
  day. Known and left: a freeze asks the
  same of a writer that runs, takes one whose files won't read as on
  no disk for that step, and asks again at the next; and a pass told
  which other disks a thaw waits on is told those that read. A freeze's
  or a thaw's
  journal line the disk refuses goes in the log instead and the step
  goes on, as a pass's lines do, so a thaw keeps every writer it left
  frozen. A step that changes what's frozen saves at once, and any save
  refused is tried again at each step until one lands, not five minutes
  on, while the status, kept off that disk, and the desktop's notice
  name the writer meanwhile. The log tells of a refusal once until its
  reason changes, and once when a save lands after. A writer thawed by
  hand while every save is refused can be frozen again by a guard
  restarted then, from the record saved before its freeze. A guard a
  switch stops while the disk refuses every save of a freeze leaves no
  record of it, so a guard starting takes as frozen each of its own
  scopes systemd calls frozen that nothing remembers, by the writer in
  it, and looks again a minute on when systemd doesn't answer, each
  wait twice the last up to ten minutes, telling of a failure once
  until its reason changes and once when a look lands after. A scope
  with no writer of its own is told of with the `systemctl --user
  thaw` that ends it, and one running is left alone. A look stops at
  its first unanswered ask, since every ask would wait out the
  manager's patience, taking the silence as the manager's: a unit
  gone answers as not frozen. A writer systemd won't say is frozen or
  not stays frozen, room or not, told of once for each reason and
  asked again a minute on, as letting it go might leave it frozen for
  good. Once two asks go unanswered in a step, each writer after them
  is put off without waiting it out again, and is owed its ask half a
  minute on; one ask unanswered alone may be a connection gone stale,
  or an error of its own unit's, so it holds back no other. Each step
  asks the two owed longest whatever else goes unanswered, and the
  rest owed while the owed asks spent and those two still to ask come
  to fewer than two, as an answer, a thaw and a refusal cost no wait.
  An owed ask is spent when it goes unanswered or its thaw fails short
  of a reply on the bus, as by running out its patience, since such a
  thaw may be answered after whether the writer is frozen; owed asks
  spent before the two silences count too. A reply, the manager's
  refusal or the bus's word for a manager gone, comes within the
  patience though not always at once, and keeps the connection, which
  any other failure drops for the next call to make afresh. Making it
  is bounded by a patience of its own, as zbus bounds only calls, so a
  call that dials may wait two: a dial runs on a thread of its own,
  and one still under way past it fails the call short of a reply, and
  is kept for the next call to wait on rather than dial again, so at
  most one runs and a bus slow to answer is taken up once it does. One
  kept that failed is dialled afresh, as its failure may be long past,
  and named whenever a patience runs out until a dial connects, as it
  may be the only word of why the bus won't connect, and one condition
  read two ways would be told at every step. Every bus the guard
  dials is dialled so (`src/dial.rs`): the notice's session bus, the
  system bus it reads the power profile from, and `disk-guard thaw`'s,
  so a bus that takes the socket and never answers holds the guard's
  no longer than a patience. The command waits on its dial five, as
  nothing takes up a dial it gave up on, and a person thaws when the
  machine is slowest; it dials afresh only when a kept dial fails, as
  the daemon would, says its wait on stderr but for `--json`, whose
  stderr the launcher reads whole as the error, and names the five when
  they run out. It asks the manager to thaw every scope of the guard's
  past one it refuses by reply, so one refused keeps none after it
  frozen; one refused that the manager no longer has, or calls running,
  is no miss, but is said with its refusal, in text, as `not_frozen` in
  its JSON and in the launcher's line, as the daemon journals one, since
  systemd's word can be wrong. Any other state counts as frozen, thawing
  and one the code never names included, for the command and for the
  daemon's thaw alike, so neither reads a writer still stopped as done.
  A freeze given up on, or a scope nothing remembers, still counts as
  frozen only while systemd calls it frozen or freezing, as one thawing
  is on its way to running and taken as frozen would be spared. When any
  refused may stay frozen it says how many of every scope asked weren't
  thawed, each with its refusal, and which were, and exits failed,
  suggesting the thaw again; the lines it writes then are a courtesy, so
  a failed write never takes the refusals' place. A call short of a
  reply is the manager's silence, so it ends the thaw unavailable, as
  the daemon's look stops at its first unanswered ask, saying the ask it
  left unanswered, all it answered before and each scope it never
  asked, and suggesting the thaw again. A system bus connection on
  which no profile
  read got a reply, a bus's word that no daemon has the name being
  one, is dropped and dialled afresh at the next read once the read
  before it is stale, as one whose bus restarted answers nothing and
  would read unsaved for good. A
  step puts the rest owed off again, keeping when each was first put off, so past the
  first two silences a step makes two spent asks at most, and no count
  of units that never answer, nor a step come late, can hold a writer
  for good: each put off since is served after it. One owed walked
  ahead of the two owed longest may still wait a step, as they're
  counted before they're asked, and one of them not asked this step
  holds no wait from the writers walked after it. A writer put off is
  told of once, naming the two, until at most one frozen writer's ask
  is left unanswered, as one unit's own error isn't the manager's.
  With room each ask is a thaw too, refused before the manager is
  asked, so a step waits out eight calls at most while the manager
  answers nothing, each two patiences at most where it dials. Before
  two silences, a thaw that waits out its patience
  while the manager still answers whether a writer is frozen isn't
  counted as one, so each such writer costs its patience in the step,
  uncapped. One whose thaw is refused while systemd calls it frozen
  is tried a step on, and after a second refusal a minute on, not at
  every step; one systemd no longer has, or calls running, is let go,
  though its thaw was refused.
  Any other writer in a scope of the guard's was frozen and thawed, and
  is left alone. Never the guard,
  nothing in a session, nothing of another account's. It thaws once the disk
  is no longer nearly full, as a step begins and before its surveys and
  passes, or by `disk-guard thaw`, after which it's never frozen
  again.
- **Nix.** The system daemon lists the dead paths every six hours in a spare
  moment, and on a filling disk also half a minute after a root leaves and
  two minutes after a process holding paths ends, since a listing of a
  large store takes a core for minutes. A listing that expired generations
  or found its batches stale brings another, though short of nearly full
  not until the last has rested nine times its own length, a rest a restart
  keeps, so listing takes about a tenth of its time, or a quarter while
  generations expire during each. Its length counts
  at most the half hour a listing may run, since it is heard only at the
  step after it ends, and a pass between may have taken hours. The one
  listing that owes no rest is one under way while generations expired,
  which may have begun before what they kept was garbage: once it's kept
  the next begins unrested, the guard saying so, though still only once
  the machine has room. On 7 December the next rested nine times the
  first one's length while a pass reached with the first, freed nothing
  and rested the store six hours. Two listings in a row may begin
  unrested, since a store that goes from healthy to filling while its
  listing runs expires routine generations in the step that begins that
  listing and young ones in the step that begins the next. Generations
  that expire while the second runs wait out its rest, the guard saying
  so once, at the first that finds a rest owed, since any account may
  ask for a pass that expires and each listing could otherwise bring
  the next without end. Nearly full no listing owes
  a rest, so nothing is said of one and a listing begun there ends the
  row, though an ask given there skips no rest short of it. A listing
  that failed rests the same however full the store, since it freed
  nothing, and Nix's locked one held the lock all along. A failed
  listing is saved nowhere, so a restart forgets its rest. It lists without
  Nix's garbage collector lock, which every other collection waits on,
  Nix's own near `min-free` included, and which a laptop's listing held
  24 minutes on 24 November: the store's entries are read first, then
  the roots through `nix-store --gc --print-roots`, which takes no lock,
  and the dead are the entries outside the roots' closures, with each
  kept path's deriver and its closure while `keep-derivations` is on, as
  Nix keeps them. A path added between the two readings is rooted by
  then or not listed, and deleting takes the lock and refuses one that
  came alive. A reading naming no root in the store fails the listing,
  since all of it would read dead, and a question about paths asks only
  of those still valid, since a collection may delete one meanwhile.
  With `keep-outputs` on, or where Nix can't say, it says so and asks
  Nix's own `--print-dead`, under the lock, with no experimental
  features, since content-addressed derivations made Nix parse and hash
  every derivation it met, five times the CPU; one that only a
  realisation keeps is listed dead, and Nix refuses it when it's deleted.
  The garbage's own pass, which comes once something let go of some, rests
  after one that left every path it was offered, two minutes doubling to
  half an hour until one takes some, since an evaluation registering the
  same paths again brought 16 passes freeing nothing in eight minutes.
  What's left is judged by the paths still there, not by the room
  measured, which other writers move, and garbage that pass wasn't
  offered, as a root's leaving lets go, still goes at once. Garbage
  heard of at a step that couldn't measure the store's disk, where
  no pass runs, goes once a step measures it.
  It deletes them oldest first,
  in a pass of their own once something has let some go. While the disk is healthy it keeps what
  was built in the last hour, up to 5% of the disk, unless a machine gives
  its own `garbage.keep` and `garbage.budget`. A path a running process
  holds, as a temporary root, a file it has open, or a name in its command
  line or environment, and every dead
  path it reaches, is left for a later pass: Nix refuses a whole delete for
  one live path, deleting none, and each refusal costs it a whole look for
  roots. A built output goes no later than the dead derivation that built
  it, since Nix keeps a derivation while its output is there. Temporary
  roots are read again just before each delete, since an
  evaluation begun after the batch was made holds what it writes for
  minutes. A path written since the listing began, as its ctime says,
  is in no batch until the next listing dates it: the listing keeps what
  was deleted, and an evaluation that wrote it again would lose it by its
  old date. Once a batch is refused anyway, the store is listed again and
  none of the old listing's batches goes to Nix meanwhile, not even the
  rest of that pass's, since builds root again what a listing called
  dead, within minutes of it. Every delete ends with Nix reading each
  entry of its links folder, five to eight minutes a call on a busy
  machine whatever it deleted, so a batch closes only at its size, its
  paths going on Nix's standard input rather than its command line; Nix
  reads them a word at a time, so a name holding a space is left out.
  "Short of nearly full" is the store disk's own band as last measured,
  never the band a pass aims for or an account's guard asks at, since a
  garbage pass aims at healthy whatever the disk reads and any account
  may ask. The one exception is the guard's own forecast of nearly full
  or past, which starts a pass only as long before as a pass takes, so a
  rest would use up its lead: that pass is unspaced. Short of nearly
  full a pass makes one delete, and the next waits four
  times as long as the last Nix run took, refused or timed out included,
  so deleting takes at most a fifth of the store's time, a rest a
  restart forgets at the cost of one delete; a batch temporary roots
  hold whole runs no Nix and earns none. A healthy store gathers
  besides: once a pass on its disk has had Nix delete something, which
  is when Nix reads its links folder, and has left nothing it was
  offered, what the routine is offered waits an hour from the pass's end
  and goes in one delete, kept meanwhile as for the rest and journalled
  in the rest's words, since a healthy disk wants no room and the rest
  alone let a delete of seconds bring the next within the minute, five
  such passes in one hour on 18 December, each reading the links
  folder. A pass whose deletes took nothing begins no such hour, most
  being a delete Nix refused, which read no links; nor does a pass that
  left some it was offered, a batch kept for the rest or for a writer
  of Nix's database, what it gave way with unjudged, or what it never
  came to as its length cut it, and such a pass that deleted ends an
  hour under way, as an ask's within one may, so garbage of more than
  a batch, 8 GiB, goes a batch a rest as it did, an hour between them
  saving no read and keeping the disk fuller. A pass that reached its
  target was offered no more than it took, and begins the hour. Of the
  passes offered Nix's garbage,
  upkeep and the garbage's own are the routine; a reach and an
  account's ask wait on the rest alone. Only a store's disk healthy now
  gathers: measured in any other band it ends the gathering at once,
  between passes too, and a restart forgets it. Nor does a store
  within 10 GiB of Nix's own `min-free` gather, healthy or not, since
  under that floor Nix collects by itself and every build waits behind
  it. Known and left: the
  hour and the rest are both kept by the wall clock, so a clock set
  back holds Nix's deletes short of nearly full as far as it moved, or
  until a restart; and the journal gives a batch the hour keeps the
  rest's reason, so it says neither which of the two held it nor when
  the hour ends. Nor
  does a delete begin short
  of nearly full while another process holds Nix's database for
  writing, as the kernel answers for a write lock on byte 120 of
  `db/db.sqlite-shm` beside the temp roots, since that writer, a build
  or an evaluation, would then wait on the delete and read "database is
  busy". The writer is asked again before each of a delete's reruns for
  what came alive, and one found stops it, keeping what's left. Garbage
  kept for either is looked at again once it's over, whatever pass kept
  it, under the garbage's own rest, and a pass reaching for room that
  kept it ends `waiting` rather than taking what costs more to lose in
  its place, and so does an account's guard whose ask the system's
  guard answers `waiting`. Where the guard can't tell whether anything writes, it says
  so once on its standard error and waits for none. Nearly full and
  past, room comes first: batches go back to back, writer or none, until
  a pass made nearly full on the store's disk has Nix delete paths the
  listing sizes under a GiB in all. The listing judges it, by the paths
  each delete left gone however it ended, failed or refused part way
  included, not the room the pass measured, which is net of every writer
  and of all else the pass took. The next delete then rests as one short
  of nearly full does, at most half an hour, and waits for writers, until
  a delete takes a GiB; and the guard warns once, as the rest begins,
  that Nix's garbage frees too little to delete back to back. Only a
  delete made nearly full starts the rest, since one short of it takes
  kilobytes as a matter of course; one that took nothing, its batch held
  or come alive whole, leaves it as it was and only ever lengthens it, as
  Nix refuses a live path in moments; a pass on another disk says nothing
  of the store's garbage. The store's disk measured in any other band
  ends it, between passes too. A path Nix calls alive, and what it refers
  to, pays nothing in its batch's size until the next listing, as Nix
  refuses it while it lives, and a GiB of it would otherwise carry small
  garbage through the rest each time. It's held out of every batch, with
  what it refers to, for 15 minutes after its first refusal, doubling
  with each after to four hours, since each costs Nix its look for roots;
  then it's offered again in one batch after all the others, kept while
  any of it would be. A delete meeting four of them there gives up, a
  limit of the guard's own, holds those four longer, and leaves the
  listing offered. The batch waits from the start of that step to a
  first hold after its end, so it costs at most four looks for roots
  each 15 minutes, as when its every path was held. After that, the
  four are kept out by name, with those of any give-up before, until a
  try of the batch judges its paths or a listing comes, so the rest,
  never tried, is reached rather than held behind live ones it was
  never judged beside, however long the deletes' rest puts the try off.
  A try judges them when it takes, fails short of a give-up, or is kept
  because running programs or the system hold all of it, so what is left
  of the batch that can't go doesn't hold the four out until a listing;
  one kept for the deletes' rest, a writer of Nix's database, a stale
  listing or a stop never reached it, and the names stay. With nothing
  else to offer, they go as their own holds allow. An indirect root
  whose target went, or a process holding the store ending, sets every
  hold back to the first 15 minutes from its last refusal, since either
  may be what kept it alive; the first hold stays a floor, as roots come and
  go all day. A root re-pointed or removed another way isn't heard, and
  its paths wait the hold out. The
  rest follows the last delete that took
  something, not a refusal after it, and a pass where Nix ran no delete
  judges nothing. A
  batch sized at a GiB or more goes whatever the rest, in any pass and
  for the garbage's own pass to start, whoever asked. Garbage kept for
  the rest doesn't end a pass reaching for room, which goes on to what
  else it may take, a GiB batch behind it included; garbage kept for a
  writer still does. An account's ask whose pass took none of its
  garbage, keeping some for the rest, is answered `waiting` however the
  pass ended short of reaching, since the account reads any other answer
  as its garbage taken; the journal and status keep how it really ended.
  A rest only for deletes that took too little makes no ask wait: the
  account goes on to its own files, as this guard's reach does.
  Critically full, or forecast to be, no delete rests. A
  batch runs at most half an hour over all its Nix runs, and keeps the
  paths it deleted when stopped, as Nix deletes each in turn. It expires
  generations, never the current, running or booted one, the
  newest five, or one with a boot entry, and one under a week old only
  as «Young generations», below, says. It links the store's identical
  files weekly in a scope of its own at idle priority, only while nothing
  stalls on the disk or memory, since it can wait without cost, stopping
  when the moment ends. It runs only in the night's hours, 01:30 to 07:00
  unless `dedupe.hours` says otherwise, and stops when they end: a run
  reads every file not yet linked, and on a disk with no I/O scheduler its
  idle weight holds back nothing of that. A Mac's guard links none:
  `dedupe.every` is null there unless its machine names a span, and a
  null span is due at no time. Nothing confines a run on a Mac, and the
  one run seen there, begun at 01:30 on 17 December in macOS's background
  band, went on past forty minutes while programs from outside the
  system, those a login shell starts with among them, waited over a
  minute and a half to start. A Mac that names a span pays that for as long as
  its run goes, up to the night's end.
  An account's guard on the same filesystem asks it to
  collect rather than collecting itself; with no system daemon answering, it
  collects with `nix store gc --max` once nearly full.
- **Young generations.** A generation under a week old
  (`nix.generations.young`) is a way back to a system or a home, which
  nothing makes again, so it goes by what the guard's own last step read
  of its store's disk and never by the band a pass is aimed in or an
  account asks a collect in. It stays while that disk is healthy, and
  goes once the disk is past its filling line by its free space, or once
  the rate that has held brings it there within a pass and five minutes,
  or within fifteen minutes where a pass is longer: a held rate is
  carried no further ahead than it has held, since a forecast's lead
  grows with the passes a guard has learned, to two hours and more, and
  fifteen minutes of a build's 20 MB/s carried that far judged a disk
  filling at 64% used. A disk that won't measure is judged in the band
  its last pass left it in, and a plan (`disk-guard plan`) in the band
  it pretends. The rate that has held is the least the two-minute rate has been at
  any reading of the last fifteen minutes, no two of them over five
  minutes apart (`Fill::sustained` in `src/decide.rs`), since a pass
  steps nothing while it runs and the reading after a long one can't say
  when in it the bytes came. A forecast by the two-minute rate alone
  still sends its pass, which takes everything else a filling disk
  takes. On 18 December 2026 a memory trial wrote 18 GiB to a laptop's
  disk in 41 seconds, at 62% used with its filling line at 70%, and
  deleted them three minutes on. The two-minute rate forecast filling,
  the account's guard asked the machine's to collect as a filling disk's
  does, and every system generation under a week old but the newest five
  went, about a hundred, on a disk that never passed 63.4% used. A burst
  leaves the least rate where the rate stood before it, and fifteen
  minutes after a burst of a minute began the two-minute rate is a
  thousandth of where the burst left it: on a disk still before it, a
  burst nine tenths of the way to the line holds no rate, beside a guard
  whose passes take two hours too. An average over fifteen minutes would
  read a burst as its bytes over the span, and beside such a guard
  forecast the line from a burst a tenth of the way there. A burst
  written over a rate that had held is judged by that rate, from where
  the burst left the disk: over a download's 2 MB/s and 6 GiB short of
  the line it is healthy still, and over a rate that crosses what is
  left within the lead it is filling, as is one that itself carries the
  disk past its line.

  What that costs a disk that truly fills is the forecast's lead, a pass
  and five minutes, for its young generations alone, and only where it
  fills too fast for a rate to have held. A disk of 1000 GiB still for
  twenty minutes and then written steadily from 62% used, its line at
  70%, beside a guard whose passes take a minute, in seconds from the
  first byte:

  | Written at | Its pass is sent | Its young are judged filling's | It is at its line |
  | ---------- | ---------------- | ------------------------------ | ----------------- |
  | 10 MB/s    | 8230             | 8230                           | 8590              |
  | 20 MB/s    | 3935             | 3935                           | 4295              |
  | 50 MB/s    | 1360             | 1370                           | 1720              |
  | 80 MB/s    | 715              | 955                            | 1075              |
  | 100 MB/s   | 505              | 860                            | 860               |
  | 440 MB/s   | 60               | 200                            | 200               |

  A disk whose rate has held by the time its forecast sends a pass loses
  nothing, as the two slowest here, over an hour from their line. At
  half an hour the judgement comes ten seconds after that pass is sent,
  and a faster disk's as it reaches its line, at most a pass and five
  minutes after, 355 seconds here, and never past the line. A disk
  whose builds write and free gigabytes between readings holds no rate,
  so its young generations are judged at its line too, as are those of
  a guard whose passes run over five minutes, which begin its fifteen
  minutes again each time, and of one just started, which holds no
  reading from before. `tests/guard/sustained.rs` holds these figures.

  They go in the pass that judgement sends. The pass the forecast sent
  was offered none of them, and the survey it walked spaces the next up
  to three hours off, while that pass, having fallen short, rests its
  disk a minute or more: left to those, a disk written at 100 MB/s
  passed its line with every one of them kept, until it was forecast
  nearly full. So the first step to judge them in a worse band than
  this guard's last whole survey offered them by sends the disk's
  reach through both, once (`Watched::young_unoffered` in
  `src/daemon/spacing.rs`): its young generations go after that pass's
  own survey, five minutes' walk on the laptop of 8 December, and an
  account's guard asks the machine's for the store's share from that
  pass as from any. A guard that has walked no whole survey since it
  started sends none early: a switch restarts the guard, and a survey
  at each restart on a filling disk is what the spacing is kept across
  restarts to stop.

  Of those under a week old, the last made in each local day stays
  until the disk is nearly full, by the same reading, so a disk that
  sits past its filling line keeps a way back to each day it was
  switched in: at most seven more than the newest five. On 9 December
  2026 eleven passes on a laptop each took every generation under a week
  old but the newest five, on a disk read that day at 22.4% free against
  a line at 25%.
- **Footprint.** A file's size and blocks are what it holds once read; on a
  compressed disk it can take a third of that or less, as Go's build cache
  does. Only root can read what each run of a file takes, from the extent
  items in the filesystem's tree, so `disk-guard footprint PATH...` asks the
  system daemon. It answers only for paths the asker owns or lies beneath,
  resolved first and then opened refusing any link, and walks them without
  following a link or leaving their subvolume, one walk at a time and at
  most two million entries. Each run counts once, but a run shared with a
  file outside the paths counts too, so what clearing frees can be less.
- **Account.** `disk-guard account [PATH]` says where a disk's bytes are by
  the filesystem's own count, not by files' sizes, which count a shared run
  once for each file and nothing of what no file holds. First the disk's
  own lines, which sum to its size: on Btrfs, from sysfs, what the data,
  metadata and system chunks store, the room those chunks hold empty and
  what's unallocated. `f_bavail`, which the bands read, is the data
  chunks' empty room and what's unallocated, so metadata chunks' empty
  room counts as used until a balance hands those chunks back: 56 GB of a
  1 TB disk on 9 December. Then the stored data by class, each in the
  bytes only it holds and those it shares, and what no class has counted
  as a line of its own, never left out. Anyone may ask, and asking walks
  nothing: the classes are as the machine's guard last counted them.
  `--json` says too when the account's guard began its last whole
  measure of what holds the disks (`holders_measured_at`), which dates
  the sizes its status says, or nothing where none has ended, and
  since when that guard owes one for a disk short of room
  (`holders_owed_since`, from its memory), or nothing where it owes
  none, or owes one for a clear by hand alone.
  Where the machine's config names one (`account.chunks_short`, a
  `file` and something on the disk it is `of`), the account of that
  disk says the word of a night's balance that ended with it short of
  room in no chunk (`src/cli/short.rs`): a paragraph in words, and
  `chunks_short` in `--json`, the second the night ended, the bytes in
  no chunk and the bytes below which it is short. Such a disk fails
  writes as full while every line above shows room. The word is the
  night's reading and not the disk's now: it stands until a night ends
  with room enough, however the disk has moved since, and what is in
  no chunk now is the account's own `unallocated`. No word kept, or
  a word of another disk, says nothing, and a word that won't read, or
  one kept of a disk that can't be told, is said as unread with why,
  never as room enough. A machine's config that won't read names no
  word, so `chunks_short` is then null beside a `budgets_unread` that
  says why. The parse refuses a `file` or an `of` that isn't a plain
  absolute path; that the file is where the night keeps its word is
  held by the module's check
  (`disk-account-says-the-disk-a-night-left-short`), for the place
  the module names. The NixOS module
  names the file where the machine balances its disk by night
  (`modules/disko`), and the guard does nothing for it but say it.
  `--json` answers one function's value (`cli::account_answer`, and
  `cli::account_answer_beside` for a reader of several disks), which
  the [disk-account daemon][1] holds ready on a socket for a page that
  watches, so the command and the page never say a disk differently;
  neither guard serves it. The daemon's record tells no path and no
  folder's name, which the command says to whoever runs it. It tells a
  class's name, a store kind's name and each `made_by` and `for` as the
  words they are, so none may come to hold a path or a folder's name:
  the guard's check of its config refuses one that holds a `/`, as a
  machine is built (`accounting::told_whole`), since a record tells
  such a word as nothing and a page would draw a row with no name.
  Each field the answer says is named in
  `tests/guard/account_fields.txt`, which a case holds the answer to:
  add a field there too, or no record tells it. A line's second word
  there is how a record tells the field, and the case holds what the
  answer says to it: a size said as text, or a word that holds a `/`,
  fails here, where the daemon's suite would tell it as nothing and
  stay green.
- **The page.** The same account is one page Joel opens, at
  `http://sites.localhost:8484/disk/` (`site/`): under a head of a crest
  line, its title and one fixed sentence of purpose, one outline whose
  rows open in place. The hold opens on the disk drawn as a ship's hold
  in section, each class a crate to scale under his load line. Then come
  each class past what it may hold, each held to no line, as rows of
  their own or, where more than three, folded behind «Held to no line»,
  or behind «Not judged» where the lines went unread, those within their
  lines folded into one row where any is, what keeps the Nix store, under
  its class or its own row, and the drives, by what they were written
  and how worn. It is a live
  site on the local sites' kit (modules/local-sites/AGENTS.md), fed by the
  disk-account daemon's `disk-account` records through `/feed/disk`, and
  mounted and listed on every machine that imports the local sites
  (modules/local-sites/disk.nix), as the network page is. The feed asks
  at the daemon's socket, `daemons/disk-account.sock` in the account's
  runtime folder, which the daemon's unit and the feed both read from
  one file (modules/disk-account/socket.nix). A machine runs the daemon
  by importing its module (modules/disk-account/home.nix), as the
  workstation role does for every account of a NixOS machine: systemd
  then holds that socket from login and starts the daemon at the first
  ask there. On a machine that imports the sites without that module,
  which the workstation role brings to every account, or one whose
  socket is gone, as a socket unit that stopped or failed takes its
  socket with it, the page says where its outline would stand that its
  daemon's socket isn't there and draws no disk, the line after says of
  each machine what holds of it, that one without the daemon shows none
  and that on one with it the unit to look at is
  `disk-account.socket`, in the account that serves these pages, and
  the foot that none is here to reach: it can't tell the two apart, so
  it never says that none runs; it names no command,
  since such a machine needn't have the guard's, and says nothing of
  how that unit stands, which it can't know. The server tells the page
  each new reason its watch is broken for, so a socket that comes back
  and refuses, or whose daemon hangs up, moves the page to a daemon
  that isn't answering, and one that goes again moves it back; a
  reason that changes again inside ten seconds of the last told is
  told late, once the ten have passed. That is not the unit's ordinary
  failure: systemd holds this unit's socket, a held socket takes a
  connection whether or not a daemon comes to answer it, and such a
  try of the server's doesn't end while the socket is held. The server
  tells a try left unanswered five seconds as a daemon that took the
  connection and hasn't answered, so with the unit started and its
  daemon not answering, a page goes on saying the socket isn't there,
  or that it is reaching its daemon, only until it is told so. It
  promises no reading,
  though one comes within seconds of that unit's start. The page
  tells that machine by the server's own line for a socket it couldn't
  reach, ending in the kernel's number for one that isn't there, so a
  daemon that was reached and refused in words holding the same is one
  that isn't answering.
  Where its socket stands and refuses, or its daemon hangs up or takes
  the connection and says nothing, the page says its
  daemon isn't answering, or, where it has drawn the account, keeps what it drew and
  says since when that isn't live and why. With no disk drawn, the
  server's reason for a daemon that took the connection and hasn't
  answered says what the foot's opening would, so the foot says it
  once, as a sentence of its own, «Connected, and its daemon hasn't
  answered»: fewer words than the server's, since the skill's probe takes
  a line of eight words with no figure in it for one that explains, and
  counts a contraction as two. Only the page's own sentences are kept
  under that count: a reason of three words or more with no figure, as
  of a daemon that hung up, is past it at the foot, and no case holds
  such a line to the probe. No reason reaches the
  foot with the socket's whole path, which takes lines the foot keeps no
  room for: the page cuts the server's line for a socket it couldn't
  reach to why, with a disk drawn as with none. The foot stands last on
  the page, its words held beside its dot, with nothing under it: so
  what it says of a page going stale, trying again and coming back
  broken moves nothing, however many lines that takes, and neither does
  what it says after of a record the page couldn't read or a reason the
  server gives in more words than the kit's. A page
  holding no account says why at its foot in its own words,
  and never that this is how it stood then, since nothing stood: not
  while its daemon doesn't answer, and not while the sites' server is
  away, when it says only that it isn't reaching the server and is
  trying again. A page whose address names a disk not told still shows
  the other disks' figures as places to go, so it keeps the kit's
  line, since when and how it stood. The address names a disk as
  `#disk=` and its mount, and only by a name that opens on `/`, is no
  longer than a path can be, 4,096 as a script counts a string's
  length, and holds no control, mark of format or line break; any other
  leaves the page as it is and is drawn nowhere. Those are four
  categories of character (Cc, Cf, Zl and Zp), and not every character
  a reader cannot see: a variation selector passes, and so does a space
  at a name's end, so a name may read letter for letter as a told
  disk's and name none. The slashes a name ends on are dropped, `/`
  itself kept, so `#disk=/home/` names `/home`. The address is
  anyone's to write, and the rule of what a name may be bounds what
  a link can do with it without refusing a link its words: a name that
  passes is a link's choosing all the same, and where the daemon tells
  no disk of it the page says it back in its outline's place, cut to 64
  characters and isolated from the page's own sentence, with the
  account off the page until the reader follows a link to a disk that
  is told. The page calls it the disk its address names, so the name
  goes with its address: once the address comes to hold no fragment,
  or an empty one, with no load, as Back to the page's plain address
  leaves it, a name of no disk the page holds an account of is
  forgotten and the first disk shown, as a load of that address shows
  it. A disk told in a record the page couldn't read is forgotten so
  too, the foot still saying what went unread. `#main` and
  any other fragment that isn't empty and names no disk leave the name
  said, as they leave a told disk shown.
  The name is weighed so only as the address changes, and not when an
  account goes later: a told disk shown through Back to the plain
  address and told no more after is still said, with no account, as
  the disk this address names, and is shown again once told again. A
  link followed asks for another, and a load shows the first disk.
  Where the daemon's record of the disk asked for came
  and read into no account, the page says it couldn't read that
  account, and never that the daemon tells nothing of the disk or that
  it may be unmounted. What a page holding no account
  said of its daemon in its outline's place stays through
  the server's going and its return, pointing at no other line, until
  an account is held, the daemon answers or the watch breaks for
  another reason.
  The feed passes the fields the page reads off a record's top and no
  other, from a list written by hand beside the list of those the
  daemon tells there that it holds back, each with its reason
  (modules/local-sites/disk-fields.nix). Two checks hold the pair, to
  every field the daemon's record has at its top (the guard's own list
  of them, `tests/guard/account_fields.txt`, and what the daemon adds
  as it serves) and to what the page reads there, so a field added at
  the account's top reaches no reader of the feed until it is decided
  there. The gate is at a record's top and no deeper: the server trims
  by a top field's name and passes it whole, so a field added inside
  one the feed passes reaches every reader of the feed with no decision
  there, and the daemon's own table (modules/disk-account/src/serve/told.rs,
  held to the guard's list) is still the only gate, as it is for what
  it tells there today that no part of the page reads. The daemon tells
  no path and no folder's name there. The page's tests read and draw
  the record as the daemon's own suite has it served
  (`site/tests/daemons-record.json`), which a case of the daemon's
  holds to what it serves, and read the same account from it trimmed to
  the fields the feed passes. A feed can be read by any page and
  any process on the machine, and it passes each field it declares
  whole, so keeping places out of those is the daemon's to do: it tells
  the account as `disk-guard account --json`
  does, less every path but the mount its key names, every class's roots
  and each folder's and root's own name, with the count's notes as how
  many they are and unread budgets as a yes or no, and the command says
  the rest in a terminal. A record's key is `disk-account:` then its
  disk's mount, which the feed always passes and the page draws wherever
  it must say which disk it shows: where more than one is told, where the
  one shown isn't `/`, where any record went unread, and where the one
  asked for has no account. A key whose mount opens on no slash, the
  empty mount among them, names no disk, as the address has it: the
  page reads that record into no account and says it unread at its
  foot, and where it is the only record told, where its outline would
  stand too. A key is held to that one rule of the address's and
  no other, so of a mount from the root the address may still name no
  disk, or another mount, and two kinds of record are read into an
  account and drawn as a place its own address cannot open. The first
  is a record whose mount the address refuses: for what it holds, a
  control, a mark of format or a line break, or for its length, past
  the 4,096 a name may run to. Its address names no disk, so a press
  on its place, or its digit, moves the address and leaves the disk
  shown as it was. The second is one whose mount ends on a slash,
  isn't `/` and is none the address refuses. Its address names
  the mount less those slashes: a press on its place, or its digit,
  shows the disk told at that shorter mount, `/home` for `/home/` and
  `/` for `//`, and where none is told there takes the account off
  the page, which says no account of the shorter mount, beside a link
  to the place pressed that leads to the same. The daemon tells no
  key of the second kind, one that ends on a slash and isn't `/`: it
  keys a disk by the kernel's spelling of its mount (`mounted`,
  modules/disk-account/src/serve.rs), which ends on a slash only as
  `/`. It can tell one of the first, where it is started with such a
  mount named: the kernel's list writes a tab in a mount's name as
  `\011`, which the daemon reads back into the tab (`unescaped`,
  src/accounting.rs), and a joiner of no width as itself, and the
  daemon keys the disk by the name so read. Its own unit names no
  mount (modules/disk-account/home.nix), so the daemon it starts
  tells `/` alone. The two kinds are counted of a mount that is whole
  text: one holding half a surrogate pair is neither, the page can
  write no address of it, and no daemon tells one, its key being text.
  The disks are then a row of places under
  the head, laid out of the flow over room the page already keeps,
  between the head's sentence and the outline's first ink, so a disk
  told later moves nothing: the row and the outline share one positioned
  box after the head. The row covers no word and no ink, and the hull
  the hold opens on writes no word over its rail however full the disk:
  his line's words stand over the line only where open water leaves them
  room under the rail. The row is one line, which
  scrolls sideways within itself
  where the mounts outrun it and never wraps onto the outline. The place
  of a disk newly shown is brought to the row's middle, or to its start
  where the place is wider than the row, and a reading of the same disk
  leaves the row where the reader left it. The row shows no scrollbar,
  which would take room it doesn't have, and a place the keyboard's
  focus reaches is brought wholly into it, or to its start where it is
  wider than the row, from whichever side it is reached, its ring drawn
  inside its own box. A word holding a
  slash the daemon tells as nothing, so a class a machine names with one
  comes with its sizes and no name: the page draws it as a class not
  named, its bytes in the sums, judges it against no line, since the
  budget on it comes with no class, and says so once under the rows. The
  page reads no field that would hold a place, and shows sizes, the names
  a machine declares for its classes and kinds of root, the kernel's names
  for its drives, and when: when the disk was read and when its classes
  were counted, both facts inside the opened hold and said again each
  minute, so a count is never taken for now. It reads and never acts,
  and says at its foot, while live, that it clears nothing.
- **The count.** A file's size says what it holds once read, and on a
  compressed disk that copies by reference it's several times what the
  file takes. What a thing takes is the runs of the disk its files name,
  and a run is held whole while any part of any file names it. So the
  machine's guard counts a Btrfs disk from its own trees
  (`BTRFS_IOC_TREE_SEARCH_V2`, which asks for root): every subvolume's
  files' runs, each placed in the class whose root lies nearest above the
  file and tallied once. A disk that keeps no such trees, as a Mac's, is
  counted as «A Disk Counted by Walking» says. A run only one place names is its own, what
  deleting it gives back; one another names too is shared. What two
  classes share is counted once as shared between classes, so the
  classes' own, that and what isn't counted sum to the data stored. Data
  kept in the tree itself and holes aren't runs, and files under no root
  are said as in no class.
  A file rewritten in part reads only stretches of a run it once read
  whole, and the disk keeps the whole run until nothing reads any of
  it. So the count also says what is kept and read by nothing
  (`kept_unread_bytes` in `--json`, a sentence in words where there is
  any): of each run, the bytes no file of any place reads, a copy by
  reference or a snapshot counting as a reader, and of a compressed run
  that share of the bytes it is kept in. It is said of the disk, each
  run once, and of every class and every thing counted apart that names
  the run, so the classes' figures can come to more than the disk's. It
  is inside what a class holds and never beside it: writing the file
  anew gives it back once no snapshot or copy reads the run either, and
  deleting the file gives back the whole run where nothing else names
  it. A count kept by a guard from before it
  read them says nothing of it, and no key, rather than none kept, and
  so does a class of swap files the account adds from the kernel's
  list where the count kept none, since no count read it. A file of
  runs keeps the stretches read of a run where its place reads less
  than all of it, and the tally takes them from the file only for a
  run no place reads whole, joining those that meet as it gathers
  them: a run a thousand snapshots read alike in ten thousand
  stretches takes the megabyte or two one reader's would. The tally
  asks whether to stop by what it reads, each file's name for a run
  and each stretch read of one alike, gathered or read past, so a run
  read in very many stretches or named by very many files keeps a
  stop waiting no longer than one run takes. A run an item says longer
  than a file of runs has a number for is kept as the longest there
  is, so one damaged item costs no count. The
  figure moves no bar and no band, and nothing in the guard acts on it.
  The machine declares its classes as `account.classes`, each by name
  with its `roots`, who makes it (`made_by`) and what it's `for`; `each`
  counts every folder straight in a root apart, as a work tree or a
  hypha's scratch, and the account lists the largest five of each. The
  module declares the store, the logs, the machine's containers and the
  rest of the system and of the homes, and in each ordinary account's
  home what an account working with agents fills it with: its work
  trees, its hyphae's scratch and its checkouts, each where the account's
  guard reclaims, its caches by program, the agents' packages by the
  host each was fetched from and the stores beside them, pi's
  session logs whole, the package stores of go, npm and pnpm, its
  containers, the call transcriber's models, and the file behind cargo's
  own filesystem where the machine gives it one (`nixos.nix`). What
  programs keep beside their caches is named too, since on 10 December
  91 GiB of one home read as the rest of it: pi's state folder by its
  five largest keepers (tool results, hosted conversations, review
  rounds, compiled code, mesh records) and then `each`, so what grows
  there next, or a copy a move left beside its folder, is said by its
  name; every other program's state and data `each`, by the folder it
  keeps them in; and an account's toolchains whole. What an account
  lays out for itself, as a folder of backups, is its machine's to
  declare beside these. A class inside another's root takes its bytes
  out of that class and out of the item it lies in. A machine that
  keeps one of these folders behind a link is told so by each count's
  note: it sets that class to null, or declares where the link leads.
  A root that comes to be after a count, as a folder a program first
  makes, has the next count read its subvolume whole, once. Every class counted
  `each` is so only on a machine of one ordinary account, so
  the names of its checkouts, trees, hyphae and caches are its own to
  read; with more accounts each class is whole, over every home. The
  account's guard empties pi's compiled code as the first of its
  caches, once the disk is nearly full, at a slower start for each pi
  after: whole, since a version's folder holds more files than the
  guard reads to date one, so none can be told as past its use
  (`home.nix`). The folder is the one pi's module has node compile
  into, which a check holds. The
  folders are where core's modules keep them, so a machine that moves
  one, or has declared one as a class of its own, replaces core's class
  by its name or sets it to null: of two classes on one root one would
  count nothing, so the guard's own check of its config refuses the
  pair as the machine is built, naming both and the mend. A root that
  isn't there marks nothing. A machine adds its own classes beside
  them.
  Changing any, or a root a program removes and makes again, as clearing
  a package store does, rereads every subvolume a root lies in once. Swap
  files are a class though none declares them, since the kernel lists
  them. A place is found by climbing the filesystem's own names, never a
  path: a file names its folder, a folder the one above, a subvolume the
  folder that holds it.
  A count reads metadata alone, and only of the subvolumes changed since
  it last read them: the tree of roots says each one's last transaction
  and where its tree's top block is, which stand still exactly while it
  does. What was read is kept as files of runs under the state folder's
  `account/`, the guard's working files and root's alone, a million runs
  to a file so the guard holds 24 MB of them at most, the tally 8 KiB of
  each file and the climb a quarter of a million folders before it lets
  them go. A count names 32,768 places at most, over every class; past
  that a class counts the next folders as itself, and the account says
  which class did, at each count until the subvolume they were read in
  is read again, since its kept runs hold them so. A
  file of runs names the places its own runs lie in and no others. Each
  file says how long its runs are, so
  one cut short, emptied or added to has its subvolume read again, and
  runs that still won't tally fail that count and have the next read
  every subvolume. A subvolume no root lies in is one place whole and is
  placed afresh at each count, so a tree moved costs no read; one a root
  lies in is read again when the classes change or it comes to lie in
  another place. A subvolume deleted while a count runs is left out of
  it; the count's own files taken from under it fail it instead. A root
  two classes declare by one path is refused with the config. One they
  reach by two paths, as through a mount of the folder elsewhere, is
  known only once it is looked at, and counts as the later class by
  name alone, which the account says. No class is named nothing or
  `in no class`. A root
  is declared by its real path: one that is a link, or
  reached through one, is taken as no root and the account says so,
  since whoever owns a folder on the way could aim it anywhere. A kernel
  before 6.10 doesn't say a folder's subvolume, and the count fails
  saying that rather than reading a disk it can't place.
  The guard counts once a night within `account.hours` (01:30 to 07:00
  unless told, null for any hour), at idle priority on a thread of its
  own. A count begins only while the machine is on the charger and
  not saving power, no writers' hold stands and no disk is
  nearly full, since it keeps its runs on one, a few bytes a run. Under
  way, it stands down as a writers' hold begins, the hours end, the
  charger goes, power comes to be saved or a disk comes to be nearly
  full, through the tally too,
  and goes on from the subvolumes it finished. A count rests where the
  machine names files to rest for (`account.rests_while_locked`):
  files another program holds locked while it works the disk hard, as
  a machine that runs builds for others keeps one locked for each
  build under way, and the system one for the length of its switch; a
  folder named stands for every file straight in it, its first 4,096
  entries, through no link. While another holds one locked a count,
  by night or by hand, waits where it is, reading nothing, and goes on
  from the folder it was in once the lock is let go, saying that it
  rests, by the file, again each hour it rests still, and that it
  goes on, with why (`src/counting/rests.rs`). A file's name is
  another program's to choose, so one a line can't say as it is is
  said quoted.
  A walk cut short keeps nothing, so a count stood down for each
  build would never end on a machine that has one under way most of
  the time. A rest lasts as long as the lock and no longer: the
  kernel lets a lock go with its last holder, so no age is asked of a
  holder that died, and a file left behind unlocked rests nothing.
  Beside a list of locks that stops reading, nothing else ends a rest
  but what ends the count: a night's hours, the timer's span, or by
  hand the hand that asked. So whoever may read a file named, or make
  one in a folder named, can hold every count for as long as it keeps
  a lock there, a shared one too, and through a count at rest the
  locks that count keeps: to read a file is enough to lock it, so a
  machine names only files and folders closed to every account it
  doesn't trust with that.
  The count reads the kernel's list of locks (`/proc/locks`), once a
  second at most while it reads and each second while it rests, and
  opens none of the files: a lock it took to ask, even for a moment,
  would refuse whoever asks for the file without waiting, as a switch
  of the system asks for its own. `linux::locked` holds the reading of
  the list: a held lock of the kinds `FLOCK`, `POSIX` and `OFDLCK`
  counts, a waiter's line and a lease don't, nor a lock the count's
  own process took, since a count that rested for its disk's lock
  would rest for itself, and a file is known by its device's two
  numbers and its own. Its own is told by the process's number, which
  a lock whose taker has ended keeps in the list: a count handed that
  number anew reads beside such a lock. That is no chance alone: the
  list is open to every account, numbers are handed out in order and
  the count's hour is known, so an account that starts processes
  enough can bring the number round, and gains a niced count reading
  beside the work. The list is read only while a file named
  stands, and once more where it names none, since the kernel lists a
  page at a time and can leave a held lock out of one reading; a look
  reads it a line at a time to its end, however long, since a list
  refused for its length would end every rest at the word of any
  process that took locks enough on files of its own. Such a process
  sets instead how long a look takes, two readings of its list, so a
  look asks every 4,096 lines whether the count is to stop and reads
  no further where it is. A list that stops
  reading under a count at rest ends the rest, and the count says
  that and not that the lock let go.
  A count rests too while the machine's work waits on its disks,
  where the machine names a share to rest at
  (`account.rests_while_stalled`, hundredths of the last minute, over
  none and at most a hundred; `src/counting/stalls.rs`). A walk reads
  folders as fast as the disk gives them, and on a quiet machine that
  reading is most of what the kernel counts as all work kept waiting
  on a disk: a walk of a cold disk of 13 million files waited on it
  for seven tenths of its time. A machine that judges by that figure
  whether it has room for more work, as one that runs builds for
  others may at its door, would turn work away for a count alone. So
  once a second at most the count reads the share of the last minute
  that all work stood waiting (the `avg60` of the `full` line of
  `/proc/pressure/io`), its own reading among it, and reads nothing
  while that is at or past the machine's share, looking again each
  second: alone it holds the figure about there, so a machine names a
  share well under the one its door turns work away at, and beside
  work that keeps the disks busy it stays out of the way. The rest
  is what the share costs: a count alone reads for about the share
  it is given over the share it would wait at full speed, a
  fourteenth of its speed at a share of 5 on that cold disk, so a
  walk of five and a half minutes takes about an hour and a quarter,
  and a machine sets the span its count is given by that. Alone a
  count so rests and reads by turns every few seconds a night
  through, so it says that it rests, with both shares, the first time
  it does, and after that how long it rested, at a rest an hour or
  more after it last said so; it never says that it goes on. The
  stall is asked after first and the locks once it is under the
  share, so a lock taken while a count rests for a stall is rested
  for as the stall ends, before anything is read. A kernel that
  keeps no such word, a Mac's among them, rests no count, which is
  said once as a warning, and so is a word that stops reading under
  a rest: on the machine that asked for the rest the count then reads
  at full speed, as it did before the machine could ask. Known and
  left: a walk asks whether to rest once a folder and lists a folder
  whole, so one wide cold folder is read through whatever the share;
  the share is of all the machine's work, so any account that keeps
  a disk busy past it holds every count at rest, and the locks a
  count keeps, for as long as it does, as whoever may lock a file
  named holds one; a count beside work that keeps the disks past the
  share for its whole span ends at the span unfinished; and that a
  count alone holds the kernel's slower figures under a door's is
  the kernel's doing, which no case here shows: it is read on the
  first machine that names a share.
  What ends a night's count ends one at rest within a second,
  and the line says what ended it. A count at rest keeps what it had
  in mind, its disk's lock and the lock its machine names
  (`account.reads_lock`), and the seconds it says it took hold the
  rest. Five things are known and left: a file on Btrfs is never found
  locked, the list naming its device by numbers stat doesn't give, so
  a machine names a lock on a disk of another kind, as `/run` is; a
  count run inside a namespace of processes isn't shown a lock whose
  taker has ended, though what it started holds it still; a Mac's
  kernel lists no locks, and a count there says once, as a warning,
  that it rests for none, as any count does whose list won't read; a
  lock taken and let go within a second may never be seen; and a
  count rests for a lock only, never for a writers' mark or a call,
  which stand a night's count down as they did. A machine that is
  made, used and unmade runs no guard, since nothing on it is its own
  to clear, collect or link: it takes [`count.nix`][count] in
  `nixos.nix`'s place, whose timer asks the command for a count of
  each disk the machine names once a night
  (`jitsusama.disk-guard.count`), at idle priority for processor and
  disk, for no longer than the machine says, and which a switch
  neither starts nor ends; the unit may write nowhere but the guard's
  state folder, and a machine that takes both modules is refused as
  it is built. A VM test starts the unit under a lock another program
  holds, on a disk of each kind (`tests/vm/disks/disk-count.nix`). A
  count by hand that is told to end (SIGTERM, which a unit's manager
  sends at the end of the unit's span, when the unit is stopped and as
  the machine goes down) keeps what it had read of a disk it walks:
  it holds the signal, and from then every folder it has yet to open
  or list is refused it (`src/walked/until.rs`), so the walk runs out
  over what it holds listed, which reads nothing more; a folder being
  listed as the signal comes is listed to its end first. The count
  says first that it was told to end (`ended` in what is kept, beside
  `whole: false`), then for each class how many folders beneath its
  roots it never came to, and each root it never came to by the name
  the machine declared. It names no folder it stood at: a walk stands
  wherever its end finds it, and the file is any account's to read,
  so a name from deep in a tree its reader may not list would be
  told for a reason no machine can mend. Such a part is kept apart,
  in `account-ended.json` beside `account.json` (`keep` in
  `src/accounting.rs`), one a disk and any account's to read, and
  never in the place of the count kept of that disk: a part holds the
  classes a walk came to first and little of the rest, so where a
  count is read it would say a disk nearly empty, to a budget as to a
  person, and whoever can slow a walk past its span could have had
  the account say so each night. `account.json` so holds what it held,
  the last count of each disk that ran to its end, for the thirty
  days any count is kept; `disk-guard account` says of a disk with a
  newer part, or a part and no count, that one is kept and where,
  and a count of the disk that runs to its end lets the part go. The
  command ends 75, as one to ask again, saying whether a part was
  kept or nothing. So a disk whose walk and rests take longer than
  the unit's span says each night what was read within it, where it
  kept nothing for good. The unit's script starts no count of a
  further disk once told to end, and the unit gives a count five
  minutes to run out and keep in (`TimeoutStopSec`), whatever the
  machine gives its other units: what a walk holds listed, at most
  two million names, takes a small part of that on a quiet machine,
  and one listing a wide folder on a busy disk, at idle priority,
  may not; one ended before it has kept keeps nothing, as does a
  count of a disk's trees, which is stopped where it stands and keeps
  what a stop keeps, and an interrupt by
  hand. A pass says in the
  guard's log that it begins, or goes on, before it reads, and as it
  ends what it read of how many disks and whether it goes on
  (`src/daemon/counting/says.rs`): a count reads gigabytes, and what
  else was slow beside one is told only by a log that says when it
  read. Both are said only where a root lies where a count reads, so
  a machine with no such disk keeps its silent night. Where
  `account.reads_lock` names a file, a pass holds the kernel's lock
  on it while it reads and lets it go as it ends
  (`src/daemon/counting/lock.rs`), so whatever else reads the disk
  hard by night and locks the same file never reads beside a count.
  A count at rest keeps it, so on a machine that names files to rest
  for as well, whatever else locks this one waits for as long as the
  count rests, hours where a build runs for hours.
  A count that finds the lock held waits, said as the wait begins and
  each hour it goes on, with the tool named that tells the holder
  (`lslocks`, or `lsof` on a Mac); hours that end on the wait say, as a warning, that the
  night's count wasn't made, since a holder that never lets go, as a
  process left running with a job's lock, costs every night's.
  Whoever may read the file can hold a count off so. One that finds
  no file there, as while the account whose folder holds it is
  signed out, or one that can't be held, reads with no lock and says
  so as it begins: the guard never makes the file, opens it through
  no link anywhere along its path, and never blocks opening it. A
  pass asks once, as it begins, so the lock holds the two apart only
  where the file stands before either reads and is never replaced:
  whoever names one makes the file as its account signs in, not as
  its first job runs, and never unlinks it. A job may also only ask
  the lock and let it go, kept off by a writers' mark while it reads:
  it lays its mark and then asks the lock, and the pass, its lock in
  hand, looks for the marks once more and lets the lock go, counting
  nothing, where one stands. A step looks for the marks as it opens
  and asks the lock last, so without that look a mark laid between
  the two met a lock still free and a count that saw no mark. The
  pass reads at idle priority and holds the lock to its end, minutes
  on a busy machine, so a side that waits for it does so with a
  bound it can afford and says when it gave up. The store's read
  after the night holds no lock, and neither does a count by hand,
  which is its asker's to time.
  When it last ran a
  count to its end is the guard's own note, `account/last.json`, so a count
  by hand or one that stood down costs no night. A count that counted
  no disk where one could have been, each having failed or had no
  root there, writes no note and the guard says so: the guard that
  made it leaves it until tomorrow, and one started after tries at
  once, so starting the guard again counts a mended disk. A disk of
  another kind than Btrfs is walked by night only where its machine
  asks (`account.walks`), as the command walks it by hand («A Disk
  Counted by Walking»), through the root the night comes to, so its
  count is renewed each night and not let go for its age beside a
  Btrfs disk's. It is off unless asked: a walk lists every folder
  beneath the roots, a root disk's store among them. One walk of a
  whole ext4 root disk has been measured, by hand at idle priority
  on a machine busy with other work, as an account that is not root:
  13.46 million files holding 311 GB took 335 s, read 3.3 GB from
  the disk and held 139 MiB at its most. That is past the five
  minutes set before the run for a walk every machine would get, so
  a machine still asks, and no night has been run with it. Two
  things of such a night are known and
  unmended. A walk told to stand down keeps nothing and starts again,
  and the guard's line says so: one that takes longer than the night
  leaves it between stand-downs never ends, which a machine that
  names what to rest for is spared for the work it names. And its
  memory is held in
  the guard's own unit, under the bound that unit was given for a guard
  that holds far less. The disks after a walk that never ends don't wait
  behind it: a disk whose count a stop cut short is asked through after
  every other, that night and those after, until a count of it is kept,
  and of several cut short the one cut longest ago comes first
  (`src/daemon/counting/roots.rs`). Which were cut short is held in the
  guard's memory alone: one started again, as each switch starts one,
  begins its first night in the classes' order. A root on a mount served
  from elsewhere is on no disk of the machine's and is looked at no
  further, said once with its mount, and a mount beneath a root is asked
  nothing its server would have to answer («A Disk Counted by Walking»).
  And the count is kept under the topmost folder above its root that is
  on the same disk, which any account reaches. So
  the disks a count reads nothing of
  are a Btrfs one whose trees are out of reach, as where no sysfs is
  mounted, and one of another kind where no walk is asked for. Where
  every root is on a disk and each disk is such a one, the night
  ends the same way without a word: no line each night names a mend
  where none mends anything. A root on no disk, or a link in a
  root's place, may be all there is of a disk a count reads, so a
  night with either isn't silent, unless the nearest folder there
  above it, reached through no link, is on a disk no count reads: a
  root lies where the machine declared it, not where a link in its
  place or above it leads, which is its owner's to aim and no count
  follows. A module declares folders for every machine that most
  never make, and a machine with no disk a count reads would hear
  of them each night, so there roots declared with none lost make a
  silent night whether or not any is on a disk. A machine that
  walks, none of whose declared roots was ever made, says each night
  that nothing was counted, whatever kind its disks are: telling a
  folder never made from a disk not mounted takes knowing what was
  meant to be there. Where no folder above a root answers a look at
  all, the root is taken as lost, so a guard that can look at
  nothing says its night counted nothing. A machine
  that declares no root says its night counted nothing. A disk is
  one no count reads by the count's own word for it,
  not by the kind of error, which a call the kernel doesn't offer
  within a real count gives too, by night and by hand alike. The
  root a disk is counted through is looked for as its own count
  begins, so a first root removed or made a link while the disks
  before it were counted leaves the disk to its next root, and
  whether a root is lost is read at the last look. Each root is asked
  through once a night at most: whoever owns a folder above one can
  have it name a new disk at each look, and the night ends all the
  same. A disk is done by what its count answered and not by what
  the look named: the disk a count kept is the one it says it
  counted, and a root that is none to count a disk through, as a
  file mounted from another disk or a root removed since the look
  is, leaves its disk to the next root on it, with a line that names
  no command, since the command fails the same way. A root answered
  as on a disk no count reads leaves the disk the look named to
  its next root too, without a word: aimed elsewhere between the
  look and its count, it would otherwise end that disk's night in
  silence. So each root on a disk no count reads is asked through,
  at the cost of a look at its disk's kind. Any other count that failed ends the night of the disk
  the look named. A count that failed names the command that counts now with
  the root as a shell reads it back. A
  disk counted whose account couldn't be
  kept is none counted: it is said, journalled cut short and tried
  again. A note later than now, kept by a clock that ran ahead, is as
  none. A clock stepped a month ahead at one count has every other
  disk's count and runs read as thirty days old and let go; the next
  count of each mends it, at the price of reading every subvolume.
  A count also watches the kernel's own word that the disk is under a
  balance or another operation that moves its blocks
  (`exclusive_operation`; a paused balance moves nothing), since a run
  read where it was and again where it went would be counted twice. It
  looks before it begins, as it reads and tallies, and once more as it
  ends. Its looks as it goes are no more than five a second and only
  as frequent as its own asks whether to stop, so a move that begins
  and ends between two of them is found by what it leaves: every
  relocation makes a file in one tree of the disk before it moves a
  run, and the count takes that tree's stamp first and compares it at
  each look and last. A relocation lets its file go only after the
  kernel's word reads none, which restamps the tree at the commit
  after, so the count has the disk commit what is pending between its
  opening look and the stamp it takes: a count begun on a disk just
  come still isn't stood down for a move that ended before it. That
  commit is waited for as each the guard asks for is: a second, on a
  thread of its own, so one held up behind another doesn't hold the
  count. It writes the disk's trees alone.
  One not back in that second is left to land in its own time by the
  guard's count, which runs at idle priority: `syncfs` commits in its
  caller's own time, and every writer on the disk would wait behind a
  commit whose thread the machine's load keeps from the processor. The
  count reads on, and stands down if the stamp lands under it. While
  an earlier commit the guard asked for is still out, on whichever
  disk, none is asked and the count goes on the same way. A commit
  left so waits in the kernel, where nothing ends its thread, so a
  guard told to stop meanwhile is held until it lands, within the
  disk's commit interval: only the sync left out would free it. The
  machine's unit kills a guard five seconds into its stop, which a
  thread waiting so takes only as the commit lands, so a stop that
  meets a commit ten seconds from landing is said to have failed and
  the guard started after runs beside what is left of the old one,
  which does nothing more but hold the lock of the disk it was
  counting until that commit lands. A night's count that finds a
  disk's lock held, by that or by a count by hand, leaves that disk
  out of the pass and counts the rest, then goes on five minutes
  later with what is left of the night, and five minutes after each
  pass that finds it held still, twelve times at most: the wait is
  said once of each such disk, and nothing is journalled for a disk
  it never read. A disk held at the thirteenth pass is left until
  tomorrow, said with how many passes found it so and the command
  that counts it now, and the night ends as the disks it did count
  have it. Passes and not an hour by the clock: a night the guard
  couldn't go on with, as under a writers' hold, has tried the disk
  once, and says nothing of an hour. A night is kept as far as it
  got by every pass that didn't end it, one a stop or a disk's move
  cut short too, so the pass after reads no disk already counted
  and the next count is due from when the night first began
  (`src/daemon/counting/night.rs`). It isn't kept past a guard's
  restart, past most of a day, or under a clock set back before it
  began: the night then begins anew, says its waits again, and
  reads only what changed. Whatever a count kept is written whole or
  is read again. A
  count by hand, at its caller's own priority, asks `syncfs` then,
  which writes files' data out too and frees the one waiting. A count
  told to stop before it asks for none. A disk the kernel has made
  read-only refuses one and has nothing pending, so it is counted as
  it stands, and a disk read-only itself as it is counted has that
  said in its account's notes: what it had still to write isn't in
  the count. That is read of the disk and not of the mount it was
  reached through, by the first of the filesystem's own options in
  the kernel's list of mounts, so a writable disk counted through a
  read-only mount, as a machine's Nix store is mounted, carries no
  such note. Only a folder that can't be written through is looked up
  there, and where the list doesn't say, it is taken as read-only.
  Any other failure ends the count, said as the commit's. An
  operation seen at any look, or a stamp that
  changed, ends
  the count failed, with nothing tallied or kept but the subvolumes it
  finished, and each of those is read again if what moved was its,
  since a relocation restamps the subvolume; the VM test holds a real
  kernel to both, and to the commit beside a balance paused, which
  leaves its last restamp pending as a reclaim does. The kernel's own
  reclaim of nearly empty chunks
  (`modules/btrfs`) takes the same word as a balance, at any hour, so
  on a disk freed and filled all night a count may be stood down each
  time it begins: nothing wrong is kept, and the account says how old
  it is. The guard begins no count while a root's disk is being moved
  nor until five minutes after it last saw it so, since a night's
  balance is a dozen short ones (`src/moving.rs`). It asks only while
  a count is otherwise due, so the first count after a hold, the start
  of its hours or a start of the guard may begin straight after a
  move and be stood down by its own watch; it says the wait as it
  begins and each hour it goes on. An operation on one disk holds back
  the count of every disk. A root that is a link names no disk, so a
  disk no other root is on isn't counted by night, which the guard
  says once. A count finds its disk through one handle, taken without
  following a link: the pool it marks, the folder of sysfs it watches
  and the folder it searches are that handle's, so they are one disk
  whatever a name on the way is aimed at meanwhile, and a path through
  a link is refused. A root that is a file is searched through the
  folder it lies in: that folder is held the same way first and the
  file found beneath the handle, never by walking its name again. The
  disk's id is asked through that folder and the file itself is never
  opened, so a lease its writer holds on it refuses no count. The
  account of a file asks which disk it is on the same way, through
  the folder it is named in, the working folder for a name alone,
  where that has the file's own device number, and only a file
  mounted from another disk is opened itself. Such a file as a root
  counts no disk and says to declare a path on its own, and a path
  that is neither a file nor a folder, as a pipe or a device is, is
  refused as that and not as lying on another disk. By
  hand the path is resolved first, so root may
  name a link. A balance of the metadata gives every subvolume a new
  stamp, so the count after it reads them all once. It
  journals a `walk` line for step `account` with what it read, cut short
  where it stood down or failed; one that failed is tried again the
  next night. `sudo disk-guard account --count` counts at once: a count
  holds its disk's `lock`, so one asked for while another runs ends 75,
  as does one the disk is moved before or under, and a disk that
  isn't Btrfs is counted by walking, as «A Disk Counted by Walking»
  says. The result is
  `account.json` in the machine's state folder, kept through a start of
  the guard and read by any account, as its status file is: it names
  every class and every thing straight in an `each` root with its bytes,
  so declare `each` only where those names may be read by every account
  on the machine. A class says which part of the machine's disk it is
  where its machine declares one (`part`: one word of the letters a to
  z, as `trees` or `store`, refused at the config check otherwise), so
  a reader that knows none of the machine's paths sums the classes'
  own bytes by it; a class of no part says none. A workstation's
  classes say four (`nixos.nix`): `trees` for the agents' work trees,
  `scratch` for the quests' scratch, `logs` for pi's session logs and
  `store` for the Nix store. A count that met less
  than it was asked of says `"whole": false`: a walk that left a root
  unread, couldn't read something beneath one or came to the most it
  keeps in mind, and a count of a disk's trees that left a root out as
  a link or read a disk it couldn't write to, whose notes say which,
  so its classes hold more than it says. A root reached through a
  link is of no disk the count can tell without following it, so it
  leaves every disk's count of trees short, not one's. A folder gone
  between its listing and its opening holds nothing and leaves a walk
  whole, as a root that isn't there does: a count that rested for
  hours meets many. One moved meanwhile reads the same, and is
  counted where it lies now only if the walk came there after, so a
  note says how many were gone, with the first: the least there were,
  since a name gone between its folder's listing and its own stat is
  met not at all. A count says nothing
  of being whole otherwise, one kept before this
  was said reads as whole, and a walk stood down is kept not at all.
  Both are in the file alone: the account's own words say neither. A
  disk not counted for thirty days has its count and
  its runs let go, its folder left with the `lock` alone: removed too, a
  count of that disk could make another and begin on runs being
  removed. Its age is asked again once the lock is held, since a count
  that ended meanwhile left fresh runs. The folder a save writes
  through goes with the runs, and the note `read.json` last and only
  once the rest went: a folder with no note is never looked at again,
  so what wouldn't go is tried after the next count, as is what the
  folder's listing couldn't name. A machine turns
  the count off with
  `account.classes = lib.mkForce { }`, and `/var/lib/disk-guard/account`
  and `account.json` may then be removed. `src/counting.rs` holds the
  count, `src/counting/said.rs` its notes and what the guard says of
  one, `src/counting/reading.rs` one subvolume's read,
  `src/places.rs` the climb, `src/runs.rs` the files and the
  tally, `src/tree_search.rs` the searches.
  A file of runs opens with a line that says its layout, and a guard
  that meets one laid out another way, an earlier guard's or a later
  one's, takes it as damage and reads that subvolume again. So the first
  count after a switch to a guard that reads the parts, or back from
  one, reads every subvolume once, as the count after a balance of the
  metadata does. The line says the layout by number too, and the note
  of what was read of a subvolume says the same number: a file of
  another number is damage whatever its note says, and one that says
  none is of the first, which is how the files of the guard before the
  number are read as they stand.
  A machine holds the account to budgets, said apart from the classes
  as `account.budgets` so a class another module declares is held to
  one without being declared again: `classes` and `each` by a class's
  name for what it and each folder straight in its roots may hold of
  their own, `shared_between_classes` and `uncounted`. Each is a size
  or a share of the disk's size, and one set to null is dropped as a
  class is. The most of the disk that may be in use is no setting of
  the account's: the guard has two lines for it, which the account
  reads beside these and lists first, each under its own name. One is
  where the disk stops being healthy, the `filling` band, said as the
  use that leaves that much free, so every machine with a config has
  that row; the other is the guard's `budget`, where a machine sets
  one. `classes` takes the count's
  own rows too, `swap files` and `in no class`: what lies under no
  class's root is counted, so `uncounted` never holds it. A budget on
  a class the account doesn't declare, or on each folder of one that
  counts none apart, fails the build, so a class renamed takes its
  budget with it or says so; a class of every home counts each folder
  apart only on a machine of one ordinary account, so `each` on one
  fails the build of a machine that gains a second. They're judged
  where the account is read (`src/budgets.rs`), against the count kept
  and the disk as it is now, so a budget changed holds from the next
  reading: `disk-guard account` lists what is held, what it holds,
  what it may and how far past that it is, naming each folder past
  what one may hold or, while none is, the largest of them, and its
  JSON has them as `budgets`. The disk's use is judged on any disk.
  The rest wait on a count, and the account says so of a disk with
  none. They are judged on a folder's and a class's own bytes, what
  deleting it gives back: two folders that share their runs are each
  within what one may hold, and their class holds what they share.
  The classes are as last counted, up to thirty days before, so what
  was written since reads as not yet counted and what was cleared
  still as held until the next count, which the account says wherever
  something counted is past its budget. A config that won't read is
  said as that, with `budgets` null and why as `budgets_unread`: only
  a machine with no config is held to nothing. Nothing is cleared for
  being past one: a budget says, and what to delete stays its owner's
  to judge.
  How far past a line the disk is says nothing of how long, and a
  standing debt reads as a day's spike does. So each guard keeps the
  least each disk it watches had in use each day, thirty days of them
  by the day in UTC, in its state folder's `least.json`
  (`src/least.rs`): each place its status names is measured at each
  heartbeat, but one another's measure is out on, and each while
  the step is out on a measure of its own, which have no reading
  at that beat, with its disk asked before the measure and
  after, so
  the bytes of one disk are never kept as a day of another where a
  mount lands between them: no reading is kept at such a beat.
  Beside each day's least stands its most (`most`, by the day as
  `days` is), read at the same beats: a least within a line says the
  disk came back under it and nothing of how far over it went, so
  that no beat read a disk at or over a line could be said of no day.
  A day has a most only where its first reading was kept with one,
  and a day is begun with one only where the place has an earlier
  day kept of that disk and didn't turn to it at that beat. So a
  file an earlier guard wrote has none, nor has a day such a guard
  began, a place's first day, or a day begun again partway (after a
  turn that let its days go, a file set aside, or a place let go
  for another's room and watched again), since a most of the beats
  since would read as the whole day's and say the day never went
  over a line it did. What a most still leaves out is what no beat
  of this guard read: a day the guard wasn't running for part of,
  and the beats of an earlier guard gone back to and forward from
  within one day, which raise no most. Two mosts say more than was
  read: a day the guard before this rule began keeps the most it
  was begun with until the day is let go, and a day left before
  today by a clock that read behind stands as an earlier day does,
  so a place first watched under one begins its first real day
  with a most. A most a later guard keeps
  in another shape (anything but whole numbers by the day, a null
  apart, which is none kept) is written back as it was read, beside
  the place or beside its days set by, and for as long
  as it stands this guard keeps none of that place, which it says
  once of each such place it watches. A day let go
  takes its most with it. Nothing the guard does reads it, so it
  changes no line a disk is held to. The file is written at a day's
  first reading and then 64 MiB under its least, so a disk being
  cleared writes a few times. A reading 64 MiB over the day's most
  is kept in memory and written with the next such write, or ten
  minutes from the last write tried, as what each disk was written
  is saved: while somebody watches, the disk-account daemon reads
  every disk again when the file moves, so a disk that fills moves
  it no more often than a disk that is written moves
  `written.json`. A most risen 1 GiB over what the file holds is
  written at its beat all the same, unless the last write tried
  failed, when it waits as any rise does, so a disk with no room
  isn't asked at every beat: that daemon reads every disk
  again once one moved a tenth of a GiB, so such a write costs it
  one read more at most, where it lands after the look that read
  the move, and none on a disk that goes on filling. So a guard
  that stops, however it is stopped, takes less than 1 GiB of a
  day's most with it where its writes landed, and all that rose
  since the last that did where they didn't. Each write is
  unflushed, as swap's most is: the heartbeat's thread never waits
  on a disk that's filling. A read or a write that fails is said
  once a day for as long as it fails the same way, each as its own,
  and tried again at the next beat, a rise alone ten minutes on:
  one that lasts stands in each day's log.
  Both guards keep it, each once it has a status of its own,
  since the status names only the disks a guard's own sources lie on
  and a home on a disk of its own is its account's alone; the account
  reads both and takes the lesser of a day both kept. The machine's
  is every account's to read, made so again at each start; an
  account's guard keeps its own to its account.
  Days are kept by the place watched, with the number its disk had.
  Off Btrfs that number is a device's, which a boot may hand to
  another disk, so a place's days are a disk's only while the place
  is on the disk they were kept of: the account reads none of a
  place that is on another disk now. A place read on another disk
  has its days set by, those of the three disks it was on last, and
  takes them up again once it is back: a beat can meet a place
  between its disk's unmounting and the guard's next look, when the
  folder left is on the disk beneath. Only a Btrfs disk's days are
  set by, since its number is made from the filesystem's own id: a
  device's, and a container's on a Mac, are let go as the place is
  read on another, or the same number met again could have another
  disk take them up. Sixteen places are kept. A new one takes the
  room of one the guard no longer watches, the one whose newest day
  up to today is oldest and of those the first by its path, and with
  sixteen watched at once the rest have no day kept, which is said
  once with how many, and anew once the guard has had room since. A
  place whose disk won't say which it is for a beat is watched all
  the same, and keeps its room; one with no day kept that goes unread
  leaves the guard as crowded as it was only while it would have had
  no room. The days kept are the
  thirty newest up to today, by their count and not the calendar,
  and the account reads none after today: a clock set far ahead for
  a beat so costs one day, not thirty, and the day it leaves isn't
  said until the clock reaches it, when it reads as that day's own.
  A clock set behind leaves a day that reads as the oldest until
  thirty newer are kept. Neither is told from a real day, which
  would take a clock to trust above the one that was wrong. A key
  that isn't written as a day is none. The file is read at a guard's
  first beat with a disk. One that isn't what a guard keeps is said
  and set aside as `least.json.unread`; one that can't be read for
  another reason is left as it is, and nothing is kept or written
  until a beat reads it, since a write would take its days. Whether
  such an error passes isn't the guard's to tell, and one may at the
  next beat, so the day it begins its line says only that it is
  tried again; from the day after it names the way out, which costs
  those days: moving the file aside. That reading it fails no longer
  is said too. What a
  later guard keeps there beside what this one knows is written back
  as it was read, so going back a release loses none of it: beside
  a place's days it goes with them, set by and taken up as they
  are, and is let go where they are. Days set by in a shape this
  guard can't read are passed over alone and written back as they
  were read, ahead of those it sets by itself, where one such entry
  read with the file would set every place's days aside; a value
  there that is no list is kept beside the place until the place has
  days to set by. The release before this one
  knows no days set by, and drops them at its first write.
  Under the table the account says, of each of the disk's two lines
  the use is past, the last day kept that the disk was within it and
  on how many days kept since it was past it, or, where no day kept
  had it within, on how many it was past it and the oldest of them,
  and that days are UTC's; the JSON's row has them as `last_within`
  with `days_past_since`, the days kept since it, which may be none,
  or as `days_past` with `past_each_day_since`, the two a disk within
  its line on no day kept has had from the first, and
  `oldest_day_kept` beside either, each null where it doesn't hold.
  A name keeps the one meaning it was first given, as the machine
  forms ask (`docs/commands.md`): `days_past` is every day kept, and
  only where none had the disk within, and `past_each_day_since` is
  the oldest of them, which claims nothing of the days before it. It
  doesn't say "since before": the oldest day was read from when its
  guard started, and a day no guard ran has no
  reading, so the count of days is what tells a standing debt from a
  guard new to the disk. A day that dipped within a line by under
  64 MiB below a reading already kept may read as one that stayed
  past it.
- **What keeps the store.** The count says the Nix store as one class
  and nothing of why it is as large as it is: on 10 December a
  workstation's store held 130 GB unpacked, a tool's cache alone kept
  18 GB of it, and only a read by hand showed so. The machine's guard
  reads what keeps the store once where a night's count is over:
  counted whole, with nothing to count, or left for a disk held at
  every pass; never where a hold or a move cut the count short, which
  goes on. It reads on a thread of its own at idle priority, once the
  count's record is kept and journalled, so a slow Nix delays neither,
  and no count begins beside it. It reads by two of Nix's listings and
  no lock of its: `nix-store --dump-db` for every path's size,
  references and deriver, taken as it comes and asked for once more
  where it fails, as when a collection deletes a path Nix was about to
  describe; then `nix-store --gc --print-roots`, taken as it comes too,
  a root's line ending only outside the quotes Nix puts round a link,
  so a link that holds a line break stays one root. As Nix's collector
  does, a path keeps the derivation that built it unless
  `keep-derivations` is off, and where `keep-outputs` is on a kept
  derivation keeps what it built. The dump names one derivation a path
  where more may build it, so there what no root keeps is said as the
  most a collection takes. What stands a count down (a writers' hold,
  its hours' end, no power to spare, a nearly full disk) stands the read down
  at whichever step it is in, the dump, the roots or the sums: said
  once, journalled as a `walk` of step `store` cut short, and read
  again once the guard may. That is owed in memory alone, so a guard
  started again reads with its next night's count. Each root is sorted
  by its link's own path into the kinds the machine declares as
  `account.store.holders`:
  a kind names `links`, patterns over the link's path, with `anywhere`
  for a link wherever it lies, asked after the kinds bound to a place,
  and `made_by` and `for`, said beside what it keeps. A process's root
  is `running programs`, and one no kind names is `other roots`, the
  forty of those that keep most alone said by their own links in a
  table of their own, each with what no other root at all keeps; roots
  of one path are walked once. Those roots are said by their owners
  too, every one, each told by its link's path alone: the hypha whose
  id the path names, said by the end of its id so a hypha is one owner
  however a path spells it (the end of an id alone counts straight
  under a `quest-workspace` folder), else the tree it lies under, a folder
  straight under one named `trees`, else the link's own folder, at five
  parts of its path at the most. An owner's roots are one holder, so
  links that share their paths among themselves are said by what they
  keep together: alone is what no kind and no other owner keeps. The
  account says whether each has ended as its own guard's hyphae say,
  the machine's guard knowing none: a hypha once concluded or retired,
  a tree once every hypha listing it is and `no` while one still going
  lists it, and `not said` of any other, of a hypha whose README won't
  read and of a tree while one won't. A README reads only whole,
  between its two fences, so one cut short as it was written is
  unread, as is one whose frontmatter holds no line or isn't text,
  for the guard and the account alike; its body is read as the
  bytes it is, and says nothing of its hypha. Only a folder, or a
  link to one, is a hypha,
  asked of the
  entry itself: one whose folder or README won't read is unread,
  whatever reading it said. A folder of hyphae that is there and won't
  list, a link to one that is gone among them, leaves every hypha and
  tree short of `yes`; one that isn't there holds none, unless a
  hypha was made in it: its guard noted having listed a hypha in it
  (`quests_listed` in its memory), or a session's record or a host's
  roster, of any source that names the folder, names a hypha. That
  is a folder lost and not one never made, said with what to do:
  mount what holds it, or make it again, empty. An account that
  never had a hypha has no such folder, and waits on no hand. What
  went
  unread is said under the owners, a sentence each, each with the path
  that wouldn't read and why: the account's config, each folder once
  however many sources name it, and the hyphae by their count with
  the README of the least of their ids. Those sentences are a list as
  `store.quests_unread` in the JSON, null where nothing went unread
  and where the account has no config; `budgets_unread` beside it
  is one sentence, left out where the budgets were read. The hyphae
  are read whoever owns the store's roots, since the guard clears by
  the same READMEs. A hypha unread for more than a day, and a folder
  of hyphae that hasn't listed for as long, is said above the owners
  in a line of its own that wears a failure's mark, alone where
  nothing of the store was kept: since when, that no tree's builds
  are cleared as nobody's or as idle until it reads, and its path
  with why. It is dated by the guard's memory, which keeps the date
  its look first found it by through every later write, and by its
  last write, its folder's where it has no README, where the guard
  has dated none. Those lines are a list
  as `quests_unread_long` at the answer's top, null where there are
  none; under a day a README may be one a session is part way through
  mending, and stays the sentence under the owners.
  A tree someone holds reads `no` whatever its hyphae say, since a
  session goes on in the tree of a hypha it concluded: one the
  broker's records name a holder of, as the guard reads them before
  it clears a tree's builds (a process that still runs as it started,
  or a session a host's roster holds or a marker parks), and one that
  lies in or around such a tree. The account reads who holds a tree
  whole or says so: a folder of records, of rosters or of markers that
  is there and won't list, a link to one that is gone among them, a
  record or a roster that won't read as one, the guard's memory where
  it is there and won't read, which says how long a marker has held,
  and the kernel's word of when the machine booted where that won't
  read, each leave every tree short of `yes`. They are said in one
  sentence under the owners, by their count with the least of their
  paths and why, a list of that sentence as `store.trees_unread` in
  the JSON: null where all read and where no owner is a tree. Where no
  source names records nothing says who holds a tree, so every tree
  is short of `yes` and the sentence says that. Only a file named
  `.json` is a record or a roster, as the harness reads its own: it
  stages each write beside them under another name. Each is opened
  once, never through a link and never waited on, and read no further
  than 4 MiB, so a pipe or a link left there is said unread and holds
  no account. What a marker held until a moment ago isn't
  held, as the guard holds it five minutes more, since an account
  remembers no reading before. Of a hypha, `ended` says the hyphae are
  over, not that nobody works there. An owner is told
  by a path any account may write, so `ended` is
  a word to read and never leave to clear. Nix's own links to links
  gone aren't counted: Nix removes them each time it lists its roots,
  as the read itself has it do. Each kind's closure is said as what it
  alone keeps and what it keeps with another. Sizes are Nix's own, of
  each path unpacked, so they say which kind to look at, not what
  letting one go would free. The
  reading is kept in the state folder's `store.json` for every
  account, and `disk-guard account` says it after what each disk was
  written, its JSON as `store`, null where none is kept. A read that
  fails is said and journalled cut short too, and the last reading
  stands until the next night's. A machine with no classes counts
  nothing by night and so reads no store; one that wants none read
  sets `account.store.holders = lib.mkForce { }`, where the guard
  drops the reading an earlier one kept, and drops one kind by setting
  it to null. The guard clears no root: this is said, never
  acted on. `src/store_holders.rs` holds the sorting,
  `src/store_holders/owners.rs` the owners,
  `src/store_kept.rs` the read and the file,
  `src/daemon/counting/store.rs` the night's read,
  `src/workspaces/holds.rs` who holds a tree and
  `src/cli/store.rs` its words.
- **Swap's most.** A swap file is real disk whether it's used or not, and
  what it needs to be is answered only by how much was in use at its
  most. The account's guard reads `/proc/meminfo` at each heartbeat and
  keeps each day's most in its state folder's `swap.json`, thirty days of
  them by the day in UTC: swap in use (`SwapTotal` less `SwapFree`) and
  the part written to the disk (that less `Zswapped`, which zswap still
  holds compressed in memory). Beside them it keeps the day's most of
  programs' memory, since a hibernation has the file hold all of it:
  what is in RAM (`Active(anon)` and `Inactive(anon)`, tmpfs's pages
  among them) and swap in use, less `SwapCached`, whose pages are in
  both, from one reading, so each page counts once. Every such page is
  swapped for the hibernation or kept in its image, and the image is
  written to the file. The image keeps other pages too, the page cache
  and the kernel's own: the kernel frees down to `/sys/power/image_size`
  where it can, two fifths of memory unless set, and never keeps more
  than half. So a file is large enough when it holds the most of
  programs' memory and two fifths of the machine's memory beside, with
  room for what a day's most leaves out: it is read every 30 seconds and
  kept by steps of 64 MiB. A day keeps its first reading and then only
  one 64 MiB past its most, so a slow climb writes a few times.
  `disk-guard account` says the most of each over the days kept, and
  by how many days where not every day holds programs' memory; its JSON
  holds every day as `swap_peaks`, a day from before it was read holding
  none (`programs_bytes` null). A guard from before it was read keeps
  no such figure, so going back to one drops every day's at its next
  write. `src/swap.rs` holds it.
- **Status.** Each daemon keeps a status file, the account's in its
  runtime directory and the system's in `/run/disk-guard`, which the
  desktop and `disk-guard status` read. A Mac has no runtime
  directory, so the account's is in the folder macOS keeps for the
  account's temporary files, asked of macOS itself before any
  variable: a shell's `TMPDIR` may be a harness's own, and the
  command would read where no daemon writes. `XDG_RUNTIME_DIR`, then
  `TMPDIR`, decide only where macOS names no folder. A thread of its own writes it
  again every 30 seconds for as long as the daemon runs, from its first
  moment, on what the last daemon left until it has its own, each stamped
  as it's written: so the heartbeat says what the unit's state does, and
  neither a restart nor a long step reads as a guard that stopped, but
  a step that waits on a disk's measure, through which that thread
  writes nothing. The
  desktop asks the unit before it says one has. Its second version says
  things in sentences the desktop shows as they are: one for the machine,
  one for each disk beside its size, use, fill an hour and when it fills,
  and one for each of the last 20 things cleared, which the journal
  remembers across restarts. `src/words.rs` writes them. The fill and when it fills
  are the trend over about two hours, told once it's watched ten minutes
  and while the disk is filling now too, since builds writing and freeing
  gigabytes every few minutes swing the two-minute rate passes plan by
  either way by tens of gigabytes an hour. The disk Nix's store is on
  also carries `nix_floor`, the `min-free` Nix keeps there by collecting
  its own garbage, read from `nix config show` hourly, and `floor_at`,
  when it reaches that floor. While it's above the floor its sentence
  tells `floor_at` rather than when it fills, since Nix collects before
  it does. `Fill::ahead` in `src/decide.rs` works both moments out, and
  `band_in` leaves out a band that starts under the floor. A beat drops
  either moment once it has passed, a restarted guard's first beats on
  the status the last one left included. A disk whose last pass, in its
  band or a worse one, found nothing more to clear is `exhausted`, and its
  sentence says so rather than that the guard is clearing. A disk a
  step can't measure stays in it as last measured, or as the pass
  after that measure left it, with since when no step could and why
  (`unmeasured`) and with no fill or forecast, and its sentence
  says it can't be measured and what it was: dropped, a nearly full
  disk read to the bar and the page as one fewer and to the notices
  as healthy. No reach is due for it at such a step, and a writer
  is frozen for it, spared or thawed as it last stood, and stays
  frozen for one nothing has measured yet. The step takes the band
  its last pass left for its own, so whatever else reads a disk's
  band (who writes being sampled, the store's count standing down,
  a survey walking its roots as for a disk short of room, a
  holders' measure being owed) judges by the newest known and not
  by the step before that pass. A disk nothing has measured yet
  ranks under one known nearly or critically full and over a roomy
  one, where a writer found frozen is held for the fullest disk it
  writes on, and is journalled as critically full where its writer
  is let go. Which disk such a writer was frozen for is a guess,
  so its record says it was taken with none, and the guard thaws
  it only once every watched disk it has a file open on is under
  nearly full: while one is nearly full, critically full or
  measured by nothing it stays frozen and its record moves to the
  fullest of them, said once in the log with what its thaw waits
  for, a measure too where its step read none of that disk, and
  how to thaw it by hand, and a disk that never measures
  leaves it to that. Only the writer's own files are read, and only
  while the process of its pid may be the writer still: a pid come
  round again to another process, a writer gone and a zombie hold
  nothing on, whatever the others of its scope have open, and a
  start that won't read is taken as the writer's, its files read
  all the same. A writer a freeze cut short
  left behind is such a one, its pid kept and not its disk, and one
  taken before the record said so keeps the one disk guessed. A
  pass gives way to the thaw of such a writer only once each other
  watched disk it has a file open on, read as the pass begins by
  one walk of its files, measures under nearly full too. One that
  won't measure is judged by the band it began the pass in, as its
  step judges it by the band last measured; one nothing has
  measured gives no way, as its step would hold the writer for it.
  One the pass reads and its step couldn't is judged as the pass
  reads it: where the step after can't read it either, that step
  puts the thaw off and holds the writer for that disk, which a
  pass then gives way to the once, as to any its step can't
  measure.
  The pass's own disk is not among them, since a pass gives way to
  a thaw only short of nearly full. Where more than one writer is
  frozen for a disk the pass gives way for the first whose disks
  all have room, as the step thaws each by its own. A writer
  frozen with a record keeps the one disk it was frozen for. To everything else
  a disk nothing has measured is no
  disk yet, and counts as healthy. A beat whose measure fails
  says the same of it, since through a pass only the beats write the
  status. A beat or a step whose measure reads says it measured at
  once, a beat with the fill and forecasts the first failed measure
  set aside, a beat's or a step's, unless the disk answers with
  another size or the first failure of whoever set them aside is
  longer ago than the two hours a fill is taken over: one step
  that fails after a pass of any length keeps the fill, as a row
  that never failed does, and steps that fail for two hours drop
  it. Where a beat read between two of a step's failures the row
  is dated from the later, and what the step set aside with it
  where that beat still said the fill: one it dropped as too old
  stays dropped. So a disk the beats go on reading through steps
  that fail says its fill for as long as they do, as it does
  through a pass, though the fill is as old as the last step to
  read.
  A step sets them aside as of the
  measure that read the room it holds, so a pass on another disk,
  which keeps the next step hours away, leaves the beats that
  measure this one a fill to say; where a beat read the disk since
  with another size the step keeps nothing aside, and in another
  band no time to the next. A row's times are counted from the
  measure that read its room and its sentence says them from
  then, a pass's own last read coming long after its step began.
  A step's write and the
  beats' are weighed by the order of the guard's measures, each
  numbered as it ends, whether a step, a beat or a pass made it,
  and the newer word stands: a beat's failure after the measure
  that read the step's room is kept, as at a step whose pass ends
  hours after it measured, while a pass's own last measure, read
  after that failure, stands as measured; a step's failure gives
  way to a beat that read after it. Its `since` is the first
  failure, a beat's or a step's, after the last measure of either
  that read, and its `why` the last failure's; the room said is the
  one read last, whoever read it. A row that takes a beat's read
  over its own failure takes how the beat said the disk fills, and
  one that measured keeps its own. A measure a pass makes of its
  own disk as it clears is told to the beats' status as it ends,
  as a beat's is, in memory alone until the beat after writes it,
  though not the looks a resting pass takes of the disk each
  second, which are told to nothing: one that reads
  says the disk measured, whatever outage the beats or a step held,
  so the next begins at the first failure after it; one that fails
  says it unmeasured from then, and is counted with the beats the
  journal is told of. The outage a step found is the journal's
  still, and ends there with the steps that read. What the journal
  is told of the beats is dated from their first failure since
  the step's last write, whatever read between, so after a pass's
  read the status and the journal date one outage apart. Where a step's
  own read came in the midst of the beats' outage with no pass's
  after it, as in a step long for another reason, the beats hold
  only the last failure of the next, so its `since` is that one,
  late by as long as the beats went on failing after the read. A
  beat measures every disk the status says, a pass's own beat on
  the step's thread as the heartbeat's on its own, with the status
  let go: it takes the status up for each answer and for its
  write, so a step, which waits for the status as it looks for
  disks that went and at every write of it, waits behind no
  measure. A beat's write is made with the status held, its
  marking's reads of the state folder and the file's flush among
  it, so a state folder on a disk that won't answer holds the
  status as a measure did. While one beat's
  measure of a disk is out no other beat measures that disk: each
  measures the others and writes that one with the room last read
  of it, nothing in its row saying that room is old. The second
  beat to find the same measure out says, once of that measure,
  as a warning, which disk hasn't answered, for how long and
  what waits on it, and the beat that asked says as it returns
  that the disk answered, or as a warning that its measure
  failed and why, where that was said; a disk that never answers
  is named that once and no more, and one slow at every measure
  at each. Where the heartbeat's thread is the one out, a pass
  at work goes on, its pacer's beats stamping the status, and is
  journalled as it ends. Where the step's own thread is, in a
  pacer's beat, the guard clears nothing until the disk answers:
  the heartbeat's thread measures no disk and writes
  nothing, so the status goes unstamped and the desktop calls
  the guard silent, as it did while that measure held the
  status. A pass's own measures are told all the same. A measure
  that unwinds is held as out no longer, for the beats made
  after it. A beat
  stamps the status as it writes it, once its measures have
  answered, and each measure is taken with the forecasts counted
  down to it. The heartbeat's
  thread keeps each disk's day from the one measure its beat
  makes, and asks no disk twice. An answer is the newest word of
  its disk as it returns, however long it was out; one that finds
  a newer word in the status, a pass's or a step's told in the
  instant before the answer is taken, says nothing. A step
  measures each disk itself as it begins, and a pass its own
  disk as it works and each other at each look of a rest. Each
  of those measures is held as out too, as the step's: it waits
  there for a disk that won't answer, and while it does the
  heartbeat's thread asks no disk, since one disk answers to
  more than one path and a measure is held by the path asked,
  writes no status, the one the last guard left at a first step
  among them, and names the disk at its second beat to find it
  so, whether the status says that disk yet or not. A thread
  heeds only the other's measures, since it makes its own one
  after another. It gives up no
  measure: the guard does nothing more until the disk answers.
  So where the heartbeat's thread is out first the step goes out
  after it all the same, at its own measure or a pacer's beat,
  and says as it does which disk hasn't answered the heartbeat's
  thread and which the step now asks: held there too, it leaves
  no beat to say so. It says so as a warning once the
  heartbeat's measure is a second out; sooner, the two have
  only met, as they do on disks that answer, which is said
  plainly, with no answer after. Either is said of the first
  folder the step looks up and of the first disk it measures,
  and once more of each as it comes to the silent disk: its
  measure, and the first folder the step looks up that it
  last found on that disk, the one the step is held at. The
  step notes at each watch which watched disk each folder lay
  on, and a pass's probe which one the guard's state does, so
  a folder is on the silent disk by where it was found and not
  by its path: by the two paths, every folder was said on a
  silent disk mounted at the root, and none that a link led
  onto one was. Each watch notes its folders anew, so one it
  found gone, or on another disk, is said on its old disk no
  longer, and a probe that finds the state on a disk watched
  nowhere notes it on none. A measure behind the heartbeat's
  write into a state so found is said of the disk the state
  lies on, and a folder looked up behind it as on the same
  disk. What was found on no disk is said as beside the
  silent disk, which holds whichever disk it lies on: every
  folder at a guard's first watch, the state until a pass
  first rests after the guard starts, the state on a Mac,
  where no probe is made, and any path another program hands
  the guard, which is noted nowhere so the notes stay as few
  as the config's folders. After either, none beside it is
  named of
  that kind: four lines at the most of each kind of asking
  behind one measure of the heartbeat's, and no plain line once
  any was a warning, since said of each thing asked a disk slow at
  one measure was warned of once for every folder watched. So
  the last line names the silent disk, and what the step is
  held at only where that is the first it asked of its kind,
  beside the silent disk or of it: a step held at a later
  folder or disk, or at one it asked again, leaves a last line
  that names one that answered; the store's folder, whose disk
  a step asks several times, is often that first one. A disk
  both threads reach
  within that second,
  and that never answers, is so left on a plain line: no thread
  is left to warn of it, and the desktop's two minutes are what
  tells.
  A measure a pacer's second beat has named is said by the step
  all the same. While the step is out the heartbeat's thread
  keeps nothing either: no day's least, no swap's most, none of
  what the disks have written. What those keepers write lies
  in the guard's state, and for as long as they keep, that
  thread is held as out on the state, said as a write: a state
  folder that stops taking writes once its disk's measure has
  answered holds the thread there, and a step that goes out
  behind it says so as it goes, as behind a measure. It is held
  so in the one hold of the status in which it reads what its
  keepers are told, so its wait for a status the step is
  writing reads as no write, and it is said back from its
  write as it is let go, not answered: a keeper says its own
  failure. Its keepers done, the thread says so before it
  waits for the status to be let go in, and is out on no
  write from then: the step holds the status through its own
  write of it and may take it again first, and found the
  thread listed still, it warned of a write that had
  returned. Its measure of a disk says itself answered the
  same way, before the thread waits for the status to take
  the answer in: found out until then, a disk that had
  answered was warned of as silent and left unmeasured by a
  pacer's beat. The step is looked for once, as the keepers
  begin: one that goes out as they keep finds them writing
  still. What a pass at rest syncs there, and the opening of
  that probe, is the step's own asking, held as out as its
  measures are, and said as on the silent disk where a probe
  found the state there: the heartbeat's thread names a
  state that takes no write at its second beat, and keeps
  nothing meanwhile, so on a disk whose syncs take seconds a
  pass at rest leaves most of that thread's beats keeping
  nothing. Every other write the step's thread makes into the
  state, its memory, marks, listing, sizes and journal among
  them, is held as out by nothing, nor is what a beat reads
  there with the status held, as it marks what is kept and
  being cleared. A step
  looks for the disk each folder lies on before it measures
  any, and each look is held as out as a measure is, said as a
  lookup of the folder: one that won't be looked up holds the
  step there, the status goes unstamped, and the folder is
  named. One that was said out and then finds no folder
  where the last watch found one is warned of as a folder no
  longer, and not said to have answered: where no other
  folder of the guard's lies on its disk, that disk is watched
  no longer from that step, which a plain line of the log says
  where no failure of it is open: a folder removed or moved to
  another disk takes its disk out of the watch as readily, and
  unsaid, the disk stopped being measured, forecast and cleared
  with nothing to tell when (`watching::says`). Where another
  disk answers at its place by then and is watched there, the
  line says that in place of that no folder lies on it; and a
  disk watched again at a place whose disk was said to go is
  said to be, once, so the log never ends on a disk watched no
  longer that the status shows. A folder the last
  watch found
  none at didn't go, and its look answers as any does. Held as
  out by nothing, the disk above such a folder
  answered the heartbeat's thread, and the status was stamped
  all the while. Each asking is out by itself, so the
  heartbeat's beats that find the step out, the step's thread
  reaching neither its status nor a beat of a pass between
  them, are named as a run, with how many of its last beats
  found it so, the least the step's thread has gone reaching
  neither, and what the step is out on then,
  though the beat before found another: a step whose folders
  took seconds each to look up
  reached its status at none of them, with no line of any.
  That thread reaches its status as it comes to write it,
  whether it writes or has no news to, part way through a step
  as at its end, and a beat of a pass as its pacer begins one;
  the status's stamp isn't the measure, since a step with no
  news stamps none for half a minute. A step that fails before
  it reaches its status counts nothing. A run is named by the
  first beat, from the second to find the step out, that finds
  an asking the beat before didn't; and after a line is said
  of it, from two such beats on, then four, each gap twice the
  last, its plain lines and its warnings each at a gap of their
  own. The line counts the run's
  last eight beats, or the beats it has had where fewer, and
  is a warning where more than half of them found the step
  out, and plain otherwise: a guard at work in a long survey
  reaches no status either, and two of its beats minutes apart
  that each met an asking are no guard held. Eight beats in a
  row that find the step in begin its warnings anew and put
  its next plain line off two beats that find it out, the
  plain lines' gap left as it had grown. So the crawl behind
  a survey is warned of at its fifth beat, the first to make
  it more than half of eight, whatever lines went before, and
  two such beats on, then four. Weighed over the
  whole run, the crawl behind such a survey was said plainly
  for as long as the survey had lasted; weighed from its last
  line, two beats decided each line, and a run out at half its
  beats was warned of every time or never by where its first
  beat fell; at a gap a plain line put back to two, a run
  that stayed plain said a line at every second such beat; and
  at one gap for both levels, the crawl behind a survey's
  plain lines was warned of once, then not for as long as
  those lines had run. A
  run found out at half its beats or fewer, over any eight, is
  said plainly however long it lasts. Its first lines weigh
  the few beats it has had, so more than half of fewer than
  eight is warned of, two beats that run on at its start as
  two of three with a quiet beat between; a plain line among
  them puts the next warning off two such beats. Five beats
  together behind each quiet stretch are warned of each time,
  with no thinning. A step out at half its beats behind a
  long plain run is said plainly only at the gap that run's
  lines had grown to, a quiet stretch between or none. After
  a run's warnings, with no plain line said yet nor eight
  quiet beats between, the first beat weighed plain says a
  line: the crawl has eased. And after a warning, with no eight
  beats in a row between that find the step in, a second crawl
  is warned of only at the gap its warnings had grown to,
  plain lines said before it or none. An
  asking named only so, gone by the beat after,
  isn't said to have answered, which read as the run over; one
  out still at that beat is named as itself, and answers as
  any. A named run's end is said by the beat that finds the
  step's thread reached either, and timed to that beat from
  the first that found the step out. A beat that finds the
  step in is one of the run's beats and says nothing: the step
  is between two askings there, or at a write nothing holds as
  out, and its thread has reached nothing. It ends no count:
  beginning the run anew, it warned of a step in at one beat
  of three every minute and a half, and where the beats that
  found the step out had to run on, once in all. With either
  reached between them, the
  guard is at work, and two beats that each met an asking are
  no run. The other looks a step makes as it notes its disks
  are held as out too, each said as a lookup of what it asks:
  whether the disk of a folder that failed its lookup is
  mounted where it was, asked of that place; where a disk
  first watched is mounted, each directory above its folder
  an asking of its own, up to the first on another disk, the
  first that fails, or the root; which image it lives in and
  where its links lead, one asking of the folder; the disk
  that image lies on, asked of the
  image, which a case hands a guard (`Guard::image_with`)
  since none mounts a disk in a file; and the place its
  links lead to, where that isn't the folder itself, asked
  before the walk above it. A folder names its own disk
  where its links can't be followed, where the place they
  lead to can't be looked up or lies off that disk, and
  where the walk ends at a name no line says as it is
  though the folder's own can be said; each is said once,
  since the name stays for as long as the disk is watched
  and what the guard remembers of the disk is kept under
  it. A look above that fails ends the walk there: it
  is said as failed where it had been said out, and the
  disk is said as named below its mount whichever. An image
  that can't be looked up is said, and backs nothing the
  guard counts for as long as its disk is watched. Held as
  out the same way are the looks it makes beside its watch,
  each through the one door (`Guard::lies`): the
  store's disk as its generations, its garbage, its floor and
  its dedupe are judged, the disk an account's collecting pass
  is asked for, the disk of each folder a pass is told at work
  on before its survey until one lies on a watched disk, on
  Linux the disk of the guard's state and then of a resting
  pass's folder as its probe is made, and the disk of each
  path the machine's guard says it collects on. Some are named
  by another process: the folder a collect is asked for, one an
  account asks cleared, a tree a session left, a file a writer
  has open. So a line names
  the folder it asks of as it is only where a line can say it
  so, and quoted otherwise (`said`): one that isn't UTF-8, or
  of which more than a quote or a backslash would be escaped.
  A collect's path, and each path a heartbeat asks of, is
  first looked up on the thread that answers the socket, held
  as out by nothing: one that never answers there holds every
  asker's answer and no step. Each
  file a writer has open is looked up where it lies, held as
  out as a lookup of the file its link names
  (`Running::open_until`), so a line names the file the step
  waits on, and one that fails is said as failed. It is said
  as a writer's open file, before its name, and as under no
  disk: the name is the writer's to give, of a file that may
  be gone or another namespace's. So behind a heartbeat's
  silent measure every writer's file asked while it is out
  shares a plain line and a warning, and the last names the
  first file asked then, which may be neither the one the
  step is held at nor that writer's. Its files are walked as a
  writer is frozen, no
  further than the first on the full disk, though one before
  it on a disk that won't answer holds the freeze off still;
  and where it was taken with no record, as it is taken,
  thawed, or waited on by a pass, no further than a file on
  each watched disk, and not at all with none watched. A link
  whose name is no absolute path, a
  socket's or a pipe's, is looked up held by nothing, and one
  whose name won't read is held as the link.
  Held by nothing still, among them: the disk of each root
  the hourly marks walk, the disks a survey looks up as it
  walks, and those a walk of builds asks of a gone checkout's
  surviving folder and of the home.
  The lines that name a disk out and its answer are said with
  the status held, so that neither is said after the other's
  news; on a Mac the guard's standard error is a file on a disk
  it watches, and a write there that waits holds the status as
  the state folder's reads do. A beat of the heartbeat's thread
  that unwinds ends that beat alone, and the next is made all
  the same.
  A measure is numbered once it returns, under no lock the other
  thread shares, so two that end within an instant of each other
  may be numbered backwards, which the next measure mends. The
  numbers are kept in no file and no clock orders two words, so a
  clock set back misorders nothing; the two hours a fill is taken
  over are still counted on the clock, so one set back says a fill
  set aside again after an outage of any length, and one set
  forward drops it at once. No beat tells the journal: what the
  beats couldn't measure reaches it with the step that writes next.
  Where the status goes on saying the disk unmeasured their
  failures begin its outage from their first, said as a warning
  with how many beats failed, or join the one a step found, as old
  as the first failure of either; an outage that came and went
  between two writes, every step's measure reading, is said whole
  in one line, with when a beat first read after it, or when the
  measure of a pass or a step that read its room did where no beat
  read, and with no date where that measure is dated before the
  last of the failures, as a step's is by its beginning; and what
  they missed of a disk watched no longer is said as it goes,
  counted in the line of its going where its outage is open and in
  a line of its own where none is. Its row leaves the status the
  beats keep as it goes, unless another disk is watched at its
  place by then, so no beat measures it after. What the beats
  missed is kept in memory alone until that write: a guard that
  ends before it, killed, out of power, or stopped in a survey or
  past its patience, tells none of it, and the guard after it
  dates the outage from its own first step; a pass that heeds a
  stop ends, and its step writes and tells. The
  desktop is told from the step's own word, before the beats' is
  heeded, so a notice the status file holds for a band a beat read
  reaches no desktop while the step can't measure. The guard
  says the failure as a warning as it begins and a day on, and
  plainly once the disk has measured on for a minute, each of the
  last two with how many steps and how many beats failed; a disk no step
  ever measured is told by that line alone. A disk stays watched, with all that is held of it,
  while a folder that lay on it can't be looked up, since a device
  that fails says so of its folders as of its room; a folder that
  is gone lies on no disk, and a disk is held no longer once another
  answers where it was mounted (`src/daemon/watching.rs`). A
  folder whose lookup fails with no disk to hold, as at a guard
  started while it fails or once its hold has ended, is said
  itself by a step, as a warning that the guard knows no disk it
  lies on and watches none for it, as that begins and a day on, and
  plainly once it has been looked up for a minute; one a disk comes
  to be held for is said by that disk from then, after one plain
  line that it is. Its disk may be watched all the same, for
  another folder on it, which the guard can't tell. The journal
  alone says it: the status has no row to say it in. A `plan` or an
  `explain` looks once with no folder found before, so says none of
  it. The guard
  says the failing lookup as a warning as it begins and a day on,
  and plainly once no lookup has failed for a minute, whether the
  folder was found or went. A disk
  watched no longer while either telling stood is said to go in one
  warning, named by where it was watched, with the failures still
  open, and unmeasured still only
  where its last measure failed, a step's or a beat's, whichever
  came last: a beat's read is known by the row the beats keep,
  where none failed since the last write. That row is the word of
  a place, as the beats' record of what they missed is, so a
  read either says is heeded only while the disk still answers
  there: a disk that failed and was unmounted goes as unmeasured
  still, whatever a beat read of the folder left behind. The
  place is asked as the disk goes, through the one door and only
  where a failure is open, and one that won't answer isn't known
  to hold the disk. Known and left: a disk the beats truly read
  after its step failed, unmounted before the watch that finds
  it gone, goes as unmeasured still too, since the row can't
  tell a read of the disk from one of the folder left. After a
  step's own failure only a read that row says is newer, since a
  step that fails short of its write leaves the beats' record
  holding a read from before it. A pass is
  `passing` from its start, the survey before it included, with its
  disk, band and why, since one reaching for room runs up to two hours,
  and on a fuller disk to its last offer; it's cleared in what the beats
  write too, and a restarted guard's first beats drop the last one's.
  A band's forecast counts down beat by beat through a long pass. While
  one is at work on a disk, that
  disk isn't `exhausted`, and the pass before it gives no notice. While a disk
  is below healthy, or holds more than the config's `budget` (a size or a
  share used, which takes nothing more; one its step couldn't measure
  is weighed as last measured), `holders` says what holds the
  space: the ten biggest folders the sources name, each straight under a
  root or a cache whole, and each folder in the config's `holders.roots`,
  with whose it is (a hypha, a worktree, a cache, containers or other),
  whether the guard may clear any of it and, when not, why. Sizing them
  reads millions of entries, so a thread at idle priority does it, and
  by night: once within `holders.hours` (01:37 to 07:00 unless the
  config says otherwise), at the first step in them at which none has
  begun since they did, on a disk nearly full too. One is owed from
  the step a disk is so pressed until one ends whole, which the memory
  keeps (`holders_owed`): a disk that filled by day and is healthy
  again by its hours is measured in them once all the same, where it
  was pressed outside them and not inside, and so never measured; disks
  healthy since the last whole measure are measured no more. The hours begin
  seven minutes past the half hour, off the quarter hours timers start
  work on and off 01:30, when the night's count and linking begin: on
  11 December a measure and a sweep of trees began in one second and
  read 13 GB between them. It tells what holds
  a disk and takes nothing, so no state of a disk asks it by day: on 10
  December the account's guard read 7 GB in three minutes beside the
  person at the machine, at 15:19 and again at 20:20, for the disks
  having moved. One cut short, or owed a source the last didn't size,
  goes on within its hours only, and one under way as they end reads
  on. A clear someone asked for is measured at once, at any hour,
  where a disk was pressed since the last whole measure began, and
  goes on at once where a hold or the guard's own end cut it short:
  the memory keeps that it was asked for, saved as the clear's pass
  ends and before the ask's file is let go, so a guard started again
  before the measure begins is asked still, a step that stopped
  between the two leaving one of them; where that save is refused the
  file goes all the same, and the step's end tries again. One asked
  for while a measure reads is owed one more as that measure ends
  whole, since it may have sized the folder before the clear took from
  it: at once where a disk was pressed at a step of that measure,
  eased by the clear or not, and once however many were asked for
  meanwhile, and in the measure's hours where the disks were healthy
  throughout. What the disks did as a measure read goes with its
  guard: one stopped between the measure's end and its next step
  leaves the clear to the hours, unless a disk is pressed at the
  first step of the guard started next. A disk that fills as one
  reads, having been healthy at a step since it began, is owed one
  more too, from then. What is owed
  is kept the step it changes, as are that a measure began, that its
  thread failed and that the guard said one waits: the memory alone,
  unflushed, so a guard stopped later in the step loses none of it,
  and flushed with the rest at the step's end. On disks that owe no
  measure the ask
  ends and the measure's hours are owed one, from the first such clear
  however many the day holds (`for_clear` in the memory): kept, the
  ask began one by day at the step a disk next filled, days on, and
  ended with nothing owed, nothing read what the clear changed until
  a disk was next pressed. Nothing reads by day for the clear alone; a
  clear made within the hours is read in them though the night's
  measure has begun, and with no hours it counts as the disks having
  moved, read once the least spacing between measures allows. Until a
  measure begun after the clear ends whole the memory keeps the folder
  (`cleared`, the newest 64), and each holder it lies in, or that lies
  in it, says when the clear was (`cleared`) and that its size is from
  before. A clear dated ahead of now, the clock set back since, is
  held to the clock at the next step, and to before the next measure
  as that begins, so the measure ends its mark. An ask whose file
  can't be let go, as in a state folder gone read-only, is a clear
  made and asks for its measure as any does: the step goes on to its
  passes, its save and its status, the guard says as a warning
  which file to remove, with the line to type, and again each day
  the file stands, makes the clear no second time, marks its folder
  as clearing no longer, and tries the file again at each step,
  read or not, saying once that it is gone. The file
  is the ask by itself, so each guard started while it stands makes
  the clear once more, and on a disk that owes a measure begins one
  at whatever hour it starts. A guard's
  first step lets go of a measure owed since before the last whole
  one began, which a guard from before this was kept carries through
  its own nights untouched; a clear's ask as old stands. It is the
  first step and not the start, where no clock is known: a whole
  measure the ledger dates ahead of now lets go of nothing. A measure
  the ledger holds whole that the last guard hadn't noted as ended,
  stopped between its thread's end and the next step, is made no
  second time, which the guard's first step says in its log: a disk
  that filled and eased as that one read is owed nothing for it, and
  one a clear asked for asks for no other. A folder that first step
  finds kept as cleared with nothing owed or asked for it is asked for
  then, whether or not the ledger gives a whole measure to settle by
  (`Owed::asks_for_kept`): a guard from before a staying ask was a
  clear made could leave one so, marked with no measure to come. A
  night's measure rests a
  costly place only on a walk made since its hours began, and no
  place on a disk nearly full; one at any other hour rests on a walk
  within the day. The night the clocks are set back the hours began
  when they first did, so the second 01:37 begins no second measure.
  `holders_at` says when the last to end whole began and
  `holders_owed_since` since when one is owed for a disk short of
  room, and `status` says in words how long ago the last was beside
  what holds the most, or that nothing was measured yet where one is
  owed, as a warning once one has been owed two days. An old measure
  alone is no warning: disks healthy for a week owe none. One owed
  for a clear alone is told as none and warns of nothing, in the log
  or the status, however long it waits: its folder's mark says it,
  with its date, and where no holder is sized, so none is there to
  mark, the plain line below goes on each day. Owed two days, the
  mark says what the measure waits for, its hours and what kept one
  from beginning in them, the guard not up or a writers' hold (with
  no hours a hold alone: the least spacing is twelve hours at most),
  or that none tried since has ended whole, and no longer that it
  comes: on a machine asleep through its hours each night that stood
  untrue on the one line of it the account shows. A disk short
  of room is not among them: by day it begins none, and owes its
  own. The holder keeps the words (`late`), so the heartbeat and the
  command line, which mark each holder anew, say them as the step
  did. Owed a week, the log says so the once, plainly, with the
  folder first cleared of those kept, quoted, and how the tries
  since went, as the warning says them; a folder cleared again keeps
  its place, so one cleared an hour ago is not named for another's
  week. Other hours are offered only where hours mend it, where
  none began or each begun was cut short. That it was said is kept
  (`week_said`, `aged` in the memory) until what is owed changes,
  or reads under a week old on a clock set right. Neither warns,
  raises a band or begins a measure.
  With `holders.hours` null, as a Mac has it, which sleeps through its
  night, a measure goes by the disks' movement instead: at most every
  half hour, never sooner than a hundred times as long as the last
  took, a hundredth of the day, or twelve hours if that is sooner, and
  while the disks' use has moved less than a gibibyte since the last,
  only every six hours. A clear by hand on healthy disks waits on that
  spacing as any does, counted as the disks having moved, and the log
  says at each step a clear's ask ends at from when it is measured;
  a disk already short of room since the last whole measure, as the
  clear is made, still has it read at once. The clear stays unread,
  and so counted, until a measure begins after it, whatever is owed
  since (`Owed::clear_kept`):
  counted only while a measure was owed for it alone, a disk pressed
  inside the spacing kept the folder's old size for up to six hours.
  One made in the step a measure began is made after it, and dated
  as it is, so it is unread by that measure. The measure that reads
  it says a clear nothing had read asked for it, and nothing of the
  disks, one of which may owe its own by then. At
  twenty times, a laptop's guard read 98 GB
  for it in 19.5 hours on 8 December, and a cheaper measure only came
  round sooner.
  The guard's log says a line as a measure begins, with when, why,
  how many places it sizes and what they may rest on, a line as a hold
  has it stand down, and a line as it ends, with what it read, how
  long it took and how many places it walked, rested and spared, how
  many weren't there to walk and how many weren't sized whole, a place
  that wouldn't open for a fault among the last alone; one cut
  short says when it goes on, in its hours or as the hold ends. A
  thread that failed is said, and the next measure waits for its
  hours, or for the disks to move where it keeps to none. One that
  wouldn't start keeps nothing as begun and says so once, the line
  that a measure begins being said only once its thread is held; it
  is tried again a minute on, then twice as long after each refusal,
  up to an hour: a thread is refused at a limit on tasks, which
  lasts. A guard that has owed a measure two days says so as a
  warning once a day, with which it is: the last tried failed, its
  thread refused or ended without a word, and when; each begun was
  cut short; or none began. For the last two it says what mends it:
  other hours in `holders.hours`, or null: offered hours it is awake
  in, a machine that began a measure each night was told to mend
  what it had. A thread that fails each night is
  mended by no other hours, which would have it fail by day; a
  failure a day old or more, none tried since, says so and is offered
  the hours too. The memory keeps
  when the last began and when a thread last failed until one ends
  whole, so a guard started again any number of times says the same.
  Before then, one that has sized nothing whole says once a day,
  plainly, that no holder is sized until its hours, and past two days
  too where a clear alone is owed the measure. The memory keeps
  when it last said either, saved the step it is said, so a guard
  started again within the day says nothing more; the warning is said
  as it comes due all the same, where the plain line was the last, and
  so is the week's line of a clear.
  The memory keeps when the last began, so a restarted guard waits for
  the next as the last would have; one the last didn't finish, which it
  says, is taken as cut short. `src/holders.rs` holds it,
  `src/holders/owed.rs` what a guard owes of one,
  `src/daemon/measuring/why.rs` when one begins and why,
  `src/daemon/measuring/waits.rs` what is said of one kept waiting,
  `src/daemon/measuring/again.rs` what the next goes by and what
  starts its thread, and `src/daemon/measuring/says.rs` each line the
  log says of one.
- **A measure sizes only what changed.** On Btrfs every tree a broker
  clones is a subvolume, and Btrfs stamps a subvolume's own record with
  each change in it as the change is made, before any commit: the
  transaction and the time. A size never crosses into another subvolume,
  so a measure reads each place's subvolume's stamp before sizing it,
  keeps the size by that stamp in the state folder's `sized.json`, and
  the next takes the size from there while the stamp holds, reading
  nothing beneath the place. On 8 December four measures read 98 GB in
  58 minutes though 48 of the 1,183 places that were subvolumes had
  changed in a day. The measure's `walk` line says how many it `spared`.
  `src/subvolume.rs` reads the stamp, and the VM test proves on a real
  disk that a file written, grown, cut short or removed moves it at once
  and a write in a nested subvolume doesn't. A size is kept only where
  it is whole: one a failed read cut into is taken again, since the
  fault passing moves no stamp, while what the account may not read is
  left out of every walk until a change of mode or owner stamps it.
  The kept sizes are saved unflushed, since a measure runs on a disk
  short of room: a file a hard stop left older or unreadable only has
  more walked. Known and left:
  - A place that is a folder in a busy subvolume, as a cache under the
    home is, shares that subvolume's stamp, which moves with any write
    there, so no stamp spares it: it rests instead where its walk is
    costly, as the next point says.
  - A stamp under a tenth of a second old is none, since a second write
    to one file within the kernel's clock tick stamps nothing until its
    blocks are written out.
  - A machine that went down hard replays what was synced without
    moving the stamp, so sizes kept by a stamp in another boot are let
    go, and the first measure after a boot walks every place but those
    that rest.
  - Off Btrfs no stamp keeps a size, so every place is walked but
    those that rest; on a Mac, which tells no reads, none rests.
  - Nothing asks for a whole measure, and a size kept by a stamp has
    no age: one is taken again only once its stamp moves or the boot
    changes.
- **A place costly to walk rests.** A stamp spares a place that is a
  subvolume of its own and none of those in a home's one subvolume,
  which any write in the home moves: on 10 December a measure spared
  821 places and still read 7.8 GB walking the rest, four times a day.
  Nothing tells a guard without root what changed inside a subvolume,
  so a measure keeps what each place's walk cost beside the sizes, in
  `sized.json`'s `walks`: when, the size it gave, how long it took,
  what it read from disk and why no stamp keeps the size, where none
  does (`unstamped`, `unsettled` for a subvolume changed within a tenth
  of a second of the ask, `missed` for a fault that hid part of it,
  `failed`). A place whose stamp doesn't spare it, and whose last walk
  read 16 MiB or more from disk within the day, isn't walked: it takes
  that walk's size. At a measure begun within its hours the walk must
  also have been made since they began, so each night walks what that
  night hasn't: a night's measure begins seconds apart from the last,
  and a day's rest alone would hand every other night the sizes of the
  night before. A walk reads only what the page cache doesn't
  hold, so one that read less is cheap to make again and is made each
  measure. What a walk cost outlives a boot, as a size kept by a stamp
  doesn't. Three things end a rest before its day:
  - A clear of the guard's own that may have taken from the place at
    or after its walk: a reclaim, one that failed part way, a folder
    kept for what was written as it was emptied, and a delete a guard
    before left half done. Each is kept with its time for a day,
    under one name: an entry's by where its name lay with the links
    above it resolved, and a command's by the folder it ran in, or
    the store for a collect asked of the system's guard. An expire
    of a profile's generations is kept where the profile's own link
    lay, never where it leads: what it took is the links beside it,
    and the link is an account's to point anywhere. What made
    the clear says which it is (the offer's class, or the kind its
    journal line keeps) and never the name, since an entry's own name
    may hold the mark a command's candidate is named with: read by
    the name, a folder full of such names crowded nothing and the
    root came to stand for them. A writer frozen or let go on took
    nothing, so its line notes none. A linking of the store's files
    journals a line as it begins, so a guard stopped while it goes
    leaves the next a clear of the store, taken as twelve hours on
    or as that guard starts, whichever is sooner. A line within the
    day of a kind the guard starting doesn't know, as a guard of
    another version writes, notes no place: its kind is said once, as
    the first measure begins. A guard starting reads them from its
    journal's end, so one started between a clear and the next measure
    sizes the place all the same, taking none a day old or more. Past
    4,096 paths the folders holding the most of them stand for those,
    each at the newest of its clears' times, until half as many are
    kept and no further: the paths lying straight in a folder give
    way first, then those two levels beneath one, and so on, the
    fullest folder first at each reach, the count falling by every
    path kept beneath a folder that stands, however far down. No
    place in or over such a
    folder rests on a walk older than its time, a place elsewhere
    keeps its rest, and the guard's log says so, counting the folders
    that came to stand and the rounds the fold took, and naming the
    first three: crowded folders lying in one another give way a
    level a round, each round a reading of every kept path's
    folders, and a fold that went all 32 and left folders crowded
    says the root stands for those. A path alone in
    its folder stays as it is, and two clears beside one another stay
    where the fuller folders already brought the count to half:
    carried up, either would stand over
    places nothing took from. The root stands only where nothing
    nearer holds what is left. A clear
    a day older than the one being noted is let go first, so only a
    day's count towards that, and a path kept already is no new one.
  - Another folder at the path: a rest is of the folder walked, by its
    device and inode, so one removed and made again is walked.
  - A disk nearly full or worse: no place rests at a measure begun
    then, since which place grew is worth every walk.

  The measure's `walk` line says how many places it `rested`, and
  after it a `sized` line names each of its three costliest walks that
  read 16 MiB or more, or took five seconds where reads aren't told:
  the place, what the walk read, how long it took, the size and why no
  stamp keeps it. The ledger's entry keeps when each rested size is
  of, so a guard started again reads sizes and their days from one
  file, and a place's growth is said over the time between the two
  walks its sizes are of. A rested holder's `as_of` is when its size is
  of, and it says so in words: the day and the minute, in UTC.
  `src/holders/walks.rs` holds it. Known and left:
  - The day bounds which measure may still rest a place, not how old
    a size a holder says: that is older by the wait for the next
    measure, a day where one is made each night, and stands as long as
    none runs.
  - The ledger reads no growth of a place while it rests, then what
    it grew since its last walk at once.
  - What anything but the guard removed or wrote it never knew: such a
    place says its older size, with its day, until its rest ends,
    though the measure the disks' own movement set off may be the one
    that rests it. Nothing asks for one place to be sized sooner.
  - A guard starting reads its clears from the last mebibyte of each
    journal file, thousands of lines: a clear written before those
    within the day isn't read, and its place may rest.
  - A linking that outlives its guard is known by the line of its
    beginning, and taken as going until the next guard starts: the
    store walked after that, with the linking still going, rests on
    that walk for what was linked since.
  - A disk that hands a freed inode's number to the next folder made,
    as ext4 does and Btrfs seldom does, can have a folder made again
    taken for the one walked, until its day ends.
  - A walk whose reads can't be told never rests, as on a Mac, nor one
    a fault cut into, nor one kept from ahead of a clock set back. A
    clock set back by less than the walk's age lengthens its rest by
    as much.
- **Wear.** The machine's guard on Linux also says how hard each disk
  is written and how worn it is: what it wrote since boot, from the
  kernel's count at every step, and over the last hour awake, once ten
  minutes are watched; and for an NVMe disk its health log, which only
  root may ask for, once an hour awake, with the share of its rated wear
  used, what it wrote in its life and its hours powered on. From the
  first two, once a percent is worn
  and the boot is an hour old, it says when the disk reaches its rating
  at the boot's pace, a quarter either way at 2%, since the disk says
  its wear in whole percents, and past its rating says so instead. Each
  ask replaces the last answer, so a disk that stops answering says no
  wear rather than an old one. Only disks that can be written are read,
  which leaves out an empty slot, an optical disc and an eMMC's boot
  areas; under native multipath the health is asked of the first
  controller the subsystem holds. The unit lets the guard open the NVMe
  controllers to read, beside the clock's devices ProtectClock allows,
  and the VM test proves the ask answers through it. A laptop's disk wrote 4.2 TB in 16 hours
  of one boot on 18 November, nearly all of it builds, about a year from
  its rating at that pace, and nothing said so. The counts move every
  step, so they're written with the status each half minute rather than
  being news; a disk coming or going, or its health read, is.
  `src/disks.rs` holds it.
- **Written each day.** The kernel counts a disk's writes only since
  boot, so no day's figure outlasts one: on 10 December a laptop's disk
  had taken 19 TB in the ten days of a boot with 11% of its rated life
  used, and nothing kept a day to hold a change against. The machine's
  guard's heartbeat keeps, in its state folder's `written.json`, the
  newest thirty days it kept up to today, by the day in UTC and by
  count rather than the calendar, so a machine off for a month keeps
  its thirty, and a day a clock that ran ahead left pushes out none of
  them: what each disk was written and told to
  discard, the part of the machine's writes that was memory swapped out
  (`pswpout` in `/proc/vmstat`), and what the disk last said in its
  health log, its share of rated life used, what it wrote in its life
  and its hours powered on. A day's figure is the sum of what the
  kernel's count rose by from beat to beat, read from `/sys/block` at
  the beat: the status's count is a step old, and a step can run an
  hour. The count as last read is kept with the boot's id. A guard
  restarted in that boot goes on from it; one started in another boot
  takes that boot's count as the day's where the boot began that day,
  and starts from the count as it is where it began before, or where no
  guard kept a count yet. A disk that comes mid-boot brings its whole
  count, and one a read leaves out keeps its count for the boot, so a
  read that fails once doesn't bring the boot's whole count into the
  day. The file is written at a day's first beat and then at most
  every ten minutes, unflushed, so a reboot loses the day ten minutes
  at the most; nothing is asked of the disk for it. Every account may
  read it, and `disk-guard account` says, of each disk, the newest day
  kept, the mean and the most of the days before it, and its wear, with
  what of that day's writes was swapped out, saying no day after today;
  its JSON holds every day as `written`. `src/written.rs` holds it, and
  `src/cli/written.rs` its words.
- **The ledger.** Each measurement of the holders goes in the state
  folder's `ledger.json`, kept two days and an hour. A holder's `grew`
  is how much it grew since the measurement nearest a day old, of those
  at least an hour old and still kept, over the time between the two,
  which its sentence says:
  measures by night begin seconds earlier or later than the night
  before's, and after a night with none the growth is two days'. It
  is said in its sentence from a gibibyte, and one that grew
  5 GiB or more is listed beside the ten biggest, so a leak shows by name
  before it's big. A folder that measurement didn't size isn't said to
  grow. `src/ledger.rs` holds it. A hypha's scratch holding more than
  5 GiB is listed beside them too, says in its sentence that it's past
  what a hypha's scratch is meant to stay under, and carries that budget
  as `over`, for whoever judges the hypha to read; nothing is taken for
  it, since a budget says and never acts. On 9 December five hyphae's
  scratch on one laptop held 10 to 19 GB each and read as any holder did.
- **Keeps.** `disk-guard keeps FOLDER add REASON...` tells the account's
  guard never to clear anything in a folder, or holding one, for Joel's
  reason, every word after `add` kept as typed, so a flag for the command
  goes before it, and only `-h` or `--help` as the first word after it
  asks for help; `disk-guard keeps FOLDER remove` lets go. A refused
  `clear` says that command for the folder kept, one whose name isn't
  UTF-8 by its bytes in `$'...'`, as bash and zsh read them: said by
  its text it let go of nothing, or of the folder beside it. A quote,
  a backslash and a `!` in such a name go as their `\xNN` too, so
  pasted into a shell with no `$'...'` the line names a folder nobody
  keeps and runs nothing of the name. A name that is UTF-8 is said
  so too when it holds what the kit draws no line to type with, two
  blanks together, a tab or a line break among them; one holding a
  backslash keeps the kit's quoting, which fish reads as well. `disk-guard
  keeps` lists every keep, and `disk-guard keeps FOLDER` names the one
  covering it. The words before, `keep FOLDER REASON...` and `unkeep
  FOLDER`, still answer, offered nowhere. They live in the state folder's
  `keeps.json`, read afresh at each survey, so a keep holds from the next
  step, and judged again by a pass before each thing it takes, the file
  read only once it has changed: a pass works for hours on what one
  survey offered, and a folder kept meanwhile was cleared all the same.
  What a keep holds then is journalled as kept, with the keep. A
  command is judged there on the folder its configuration names too,
  resolved as the pass reaches it, since a link turned since the survey
  has it clear a folder no survey judged. Keeps that won't read then
  hold everything a keep could. A command held so isn't counted as run,
  so it runs at the first pass after its keep is let go. Only what a
  source offered is judged, as at a survey: no keep holds the store's
  garbage, a profile's generations or a collect asked of the system
  daemon, a keep being no root of Nix's.
  A holder a keep covers says his reason, and carries it as `kept`,
  while `clearable` and `clears` stay what the guard judged of it. The
  command marks the status file's holders itself before it ends, so
  the holder has changed by the time the answer is heard, and the
  guard marks each status it writes, and each heartbeat, the same
  way, but for the beats of a guard only starting: those move the
  heartbeat of the status the last guard left and mark nothing, until
  its first step writes its own. A machine declares its own keeps in
  the guard's config,
  `keep`, a reason by path: the
  daemon writes them into `keeps.json` marked `declared` as it starts,
  takes back those the config stops naming, and leaves a hand keep on
  the same folder as it is. A survey counts them even before a daemon
  wrote them, so a plan does too, and `remove` refuses one, since only
  the config lets it go. `src/keeps.rs` holds it.
- **Clears.** `disk-guard clear FOLDER` asks the account's guard to clear
  what it may of a folder now, without waiting for its band or for it to
  sit idle. Each ask is a file of its own in the state folder's `clears/`,
  so two never race, and the next step takes it: a pass of the survey's
  offers inside the folder that `plan::clears` allows, which is what a
  critically full disk would take, less anything occupied and the store's
  garbage, each judged for use again as it goes and paced by the disk's
  own band. That survey reads only the sources lying inside an asked
  folder or holding one (`survey::within`), so a clear starts in seconds
  rather than after a walk of every source, and it leaves what the
  holders say of the rest as the last whole survey found it. An ask ends
  with its pass, whatever the pass did, and until
  then the holders it touches say `clearing`. Only the guard knows
  which ask it made and couldn't let go of, whose folder clears no
  longer while its file stands, so the command marks as clearing
  what was asked since the guard wrote the status and leaves what
  the file says of a folder asked before (`holders::mark_beside`):
  marked by the files alone, any keep, unkeep or clear wrote such a
  folder back as clearing until the guard's next write, up to a
  heartbeat on. A holder's `clears` counts
  the same set, so what a clear offers to free is what it takes, and a
  pass drops what it reclaimed from it at once. The command refuses a
  kept folder. `src/clears.rs` holds the asks.
- **Holds.** `writer_holds` in the config names marks another program
  leaves while the disk's writes must wait for what Joel is using, as one
  did on 24 November while Chrome stalled for seconds at a time. A mark
  holds for four hours from its file's own modification time, the longest
  a call holds for (`calls::LONGEST`), and past that holds nothing: a
  holder that died before taking its mark down left it for good, the one
  hold with no end. So a holder at work for longer touches its mark. Its
  file's time is read once, as the guard finds the mark or finds it
  touched, and it is as old as the machine was awake for since, by the
  record of that the guard keeps in its memory (`clock::Awake`): a mark
  laid as the lid closed is no older for the night, to the guard that
  finds it on waking or to one started since. Time before the
  machine's boot counts whole, off or not, since no holder lives
  through a boot and that record counts a machine off as one asleep:
  a mark its dead holder left a minute before two days off held four
  hours of the boot that found it. Its age runs on the
  guard's own time from there, as a call's does, so no setting of the
  clock moves it. A mark that is a link is as old as the
  link and never as what it names, which something else may keep fresh,
  so a holder that links lays its link again. The log says once, by the
  mark's file and its age, that one holds nothing more, and again only
  after it was touched to a time that holds, was gone and back, or
  another file was put in its place. A mark that won't read holds
  nothing while it doesn't, which the log says once as a warning with
  why, since its holder believes it holds, and is as old as it was
  once it reads again: only one that isn't there is forgotten. A mark
  whose time is ahead of the clock holds four hours from when the guard
  first saw it, and its line says its age is counted from there; one
  touched between a step's reading of the clock and its look is found
  so too. Eight things are known and left: a guard started again
  says a mark too old again; a mark dated ahead of the clock holds four
  hours again after each such start; a file moved, copied or linked
  into place with an old time holds nothing from its first second, and
  one copied over a mark already said too old, keeping its time, isn't
  said; a clock stepped forward between a touch and the look that finds
  it adds the step to the mark's age, as does time before the guard's
  record begins; a clock set back takes its step off the age of a
  mark a guard started since is the first to find; time the machine
  was awake with no guard running, before a sleep, is counted after
  the sleep, so a mark touched between the two reads to a guard
  started on waking as old as that time; another file is told from
  the same by its inode number alone, so a mark taken down and laid
  anew with an old time, the filesystem handing the number back, is
  not said again; and whoever can write a
  mark's file can hold the guard's tidying short of nearly full for as
  long as it keeps touching it, which is what a mark is for. A mark's
  age goes by its modification time and not its change time, which
  only the kernel sets: no case could date a file by it, and a change
  of mode or owner would renew a mark. While any
  of them holds, a daemon starts no pass, listing of Nix's garbage, delete
  batch or store dedupe short of nearly full, and runs no producer, whose
  news keeps for the hold's end, since each writes the disk for minutes.
  A pass a hold would have kept from starting gives way to one begun
  since, at its next look (see Pacing); a clear somebody asked for goes
  on.
  Nor does it begin a measure of what holds the disks or a walk for its
  hourly marks, which read it for as long: the marks still mark again
  what the last walks kept, which reads nothing, and come to walk as the
  hold ends, not an hour on. A guard's first marks walk whatever, as it
  hears no build's use without them. A measure under way as a hold
  begins stands down at the next folder, keeping what it sized, and
  begins again as the hold ends: on 8 December one read 20 GB in nine
  minutes at 70 MB a second, and would have read on through a call
  begun under it. Its `walk` line says `cut_short`. Only a stop cuts
  a measure short: a walk told to stop ends with a word of its own
  (`anchor::NoSize`) and never with an error's kind, since the kernel
  answers a call it interrupted with the kind a stop once ended as.
  Such a call beneath a walk leaves its folder out of the size, as any
  fault does (`anchor::fault`: anything but a name gone or refused).
  One at a place's own listing, or its open, leaves the place with no
  size: it is among no holders and in no ledger entry until a measure
  sizes it, since a nought kept for it would read as all it holds
  having gone and, at the next measure, as all of it grown. What was
  kept of a place that wouldn't open stands, so the measure that next
  opens it may spare or rest it. A place short by a folder keeps its
  size among the holders, and that measure's ledger entry keeps it
  apart from the sizes whole (`short`, by `Measured::record`), so a
  guard started again says it as this one does. Growth is read
  neither up to a short size nor from one, since the folder hidden
  would read as growth once it is counted: such a place says nothing
  of growth until it is sized whole and the entry growth is read from
  sized it whole too. The
  guard's log says, once a measure, how many places weren't sized
  whole and the first three with what each one's call answered, a
  folder left out named by its path beneath the place; each name is
  quoted, since any process of the account may write one. The
  measure's `walk` line counts those places as `short`, where any
  were, and the journal's text says them as not sized whole. On 10
  December a
  Mac's guard had taken an interrupted call for a hold 3,153 times,
  each some six seconds into a measure, and finished none, so the
  fullest disk had nothing said of what held it.
  A call holds as a
  mark does: `calls_heard` names the folder of the accounts' runtime
  folders, `/run/user` on Linux by default, in each of which calls-heard
  (`modules/calls`, started by `modules/shaper`) keeps `on` or `off` in
  a file it writes every two seconds, where a machine runs it. A plain
  file dated within ten seconds of now, before or after, counts; a link
  is never followed, nothing that isn't a file is waited on, and a
  folder the guard can't read says nothing, as another account's is to
  an account's guard, which reads every one it can. A
  call heard on goes on through a minute of its file saying nothing,
  since calls-heard starts again with PipeWire, and no longer, or a
  follower that stopped mid-call would hold the disks for good; what
  another account's file says ends none. It ends once its file has
  said `off` at every look for fifteen seconds: calls-heard started
  again says so for its first two, mid-call too, and the guard looks
  every five, a hold keeping it from easing («Steps»); a look at
  which the file says nothing starts the count again, as a follower
  started twice says `off` twice with nothing between. Each
  account's call is timed by itself, and one on past four hours
  holds nothing more until it has ended once, so a
  file that says `on` for good, which on a machine's guard any account
  can keep, holds the tidying four hours and ends no hold another
  account's call asks for. Five things are known
  and left: no line says a file passed its four hours while another
  account's call still holds, only whose call holds once that one is
  over; a guard started while its call's file says nothing knows of
  no call until the file says `on` again, seconds later, as the call is
  kept in memory alone; for the same reason a file stuck at `on` holds
  four hours again after each restart of the guard; an account that
  says `off` for fifteen seconds every four hours holds a machine's
  guard short of nearly full for as long as it likes, where a nearly
  full disk's pass goes whatever; and an account that mounts a
  filesystem of its own over its runtime folder could stall a machine
  guard's look there, which takes that account being allowed mounts
  other accounts may read. On 8 December a
  reach that surveyed ten minutes and a measure that read 23 GB in
  seventeen both ran inside one call. A
  user daemon's ask to collect is answered as waiting, as the deletes'
  rest is, so its pass waits with the store's garbage rather than counting
  a failure. What a mark says counts for nothing. A nearly
  full disk is answered as ever, as is a clear Joel asked for, and what is
  already running goes on, a dedupe included. The log says when a hold
  begins and ends, and of each pass that goes though one stands, that its
  disk is nearly or critically full. While it stands, a filling disk's status says its
  clearing waits, never that it is clearing, unless it has cleared all it
  may or Joel asked for a clear there; the launcher's row says so too.
  A clear is told as at work on the disk its first asked folder lies on
  from before its survey, which walks for minutes, and no longer once it
  ends, whether it found anything or failed.
  The system's guard and the account's each read their own config, so a
  machine names its marks in both: core knows no program that leaves one.
  `src/calls.rs` reads the calls.
  A mark's path must be plain and absolute, since one the guard can't
  find would never hold it, and a mistyped one is refused when the config
  is read.
- **Notices.** The account's guard shows one desktop notice, and only once
  a disk is nearly full: a filling disk is the launcher's to show. The
  exception is the guard itself failing: a pass on a filling disk whose
  tries failed and that took nothing, measured or not, or where one
  timed out, is told once,
  with the failure's error line, and written to the system journal as an
  error, since a guard that can't clear is otherwise silent. The status
  keeps that pass as `failed` until a pass on that disk frees some by
  its own measure, or finds it no longer filling, whatever passed
  between: what a pass took and never measured ends no failure, since
  that is the survey's figure and not a measure; that pass takes
  the notice away, a frozen writer's or a nearly full disk's notice going
  back in its place, so it says how the guard stands now. The other
  way about holds too: once no disk is nearly full any longer and a
  failing still stands, the failing is told again in place of the
  notice withdrawn, by the disk as it measures then, after a writer
  still frozen. Only a pass on its own disk ends a failing, so one on
  a disk since gone or healthy again is told no more, and what was
  told of it goes. A folder its owner wrote again
  while the guard emptied it is kept, not failed. A notice the
  desktop didn't take, as when the notification server is still starting,
  is told again each step until it is or a newer change takes its
  place, a writer still frozen told before that change, since a
  freeze is told only at the step that makes it. A notice its person
  put away isn't shown again until the guard has something else to
  tell: until what it is about changes, or its urgency does. What a
  notice is about is its summary and what its words ask of them (to
  delete something, to read the journal, or nothing yet), read off
  those words, or which freeze it tells, since each freeze is told
  whatever was put away. On a disk left critically full it came back
  at each finished pass, with nothing changed but the pass's figures.
  Everything put away stays so until a notice is withdrawn, through
  other notices shown since, so a disk that goes between two states
  brings neither back once each was put away. The guard listens for
  the notification server's word that a notice closed
  (`NotificationClosed`, from the server's name alone) and takes it
  in at each step and all the while a telling waits for its answer,
  since a connection left with more of them unread than it queues
  reads no answer either. A close read before the answer to a
  replacing is of the notice replaced; a notice that lapsed, or that
  the server closed for another cause, is shown anew at the next
  telling, and one withdrawn is over, so the same is shown at the
  next cause. A bus that won't have the guard listen still shows its
  notices, as before. Known and left: what was put away is kept by
  the running guard and its connection alone, so a guard started
  again, or a session bus dialled afresh, shows what stands once
  more; a critical ask put away stays away however the figures
  worsen, until what it asks or the band changes; every pass that
  failed asks one thing, to read the journal, so another failure
  after one put away isn't shown; a notice left to lapse on a
  desktop that closes none is replaced in place as before; and a
  Mac's guard can't hear one put away, so it tells as before. The
  journal says once, by its summary, that a notice was put away and
  isn't shown again until there is something else to tell, since a
  notice that stops coming otherwise reads as a guard that stopped
  telling. What stands to be told now, once
  a disk is filling, is the status file's `notice` too, for whoever looks after
  the machine. A notice is plain text on one line: a writer's name
  and a tool's last words are another process's to choose, and a
  notification server may read markup. So each `<` and `>` is said as
  the single quotation mark that looks like it, an `&` that could
  begin an entity as `?`, and what the terminal kit keeps from a
  terminal (a control, a line separator, a mark that turns a run of
  text about) as a space. A writer's name is said between quotation
  marks, so its own words don't read on as the guard's, and a run of
  marks in it that would close the quotation to the eye (the plain
  one, the apostrophe, and the look-alikes `closes_a_quotation`
  lists) as one apostrophe, since two apostrophes draw as the mark;
  a run is one across what is drawn in no room between its marks (a
  joiner, a variation selector, a soft hyphen) and across a space
  narrower than a letter, since those leave them side by side. An
  accent that sits upon a space, or that opens the name and so sits
  upon the quotation mark, is drawn as a mark by itself, which
  is how Unicode spells the acute and the double acute, and one upon
  a mark is drawn with it, so each is of the run it stands in. The
  accents are Unicode's combining diacritical marks, the Cyrillic and
  the Hebrew accents and the kana's voiced sound marks, and which of
  them it is isn't read: a tilde upon a space is a mark as an acute
  is, though the small tilde, one character, is said as written. A
  blank Unicode calls no space, the blank braille cell or a Hangul
  filler, is a space to an accent after it. The half-width voiced
  sound mark is no mark: half-width kana spell a voiced syllable
  with it, so a name written in them is said as written.
  The list holds each character Unicode says is the same as one
  listed, or as one with a mark upon it, since a server that makes
  its text of one form turns it into the mark after the guard let it
  by, and the one letter it spells as an apostrophe and an n is said
  as those two; what only a font draws alike is known and left, as
  is a sign of another script upon a space, an Arabic or an Indic
  one. The lists are kept by hand: nothing derives them from
  Unicode's own tables, so a character left out of both a list and
  its case is found only by reading.
  The bar's disk piece says a frozen writer's name the same way, by
  a copy of the three lists that the check
  `the-disk-piece-says-a-writer-as-the-guard-does` reads out of
  `src/notices.rs` and holds the copy to, with the table of names
  that opens the case of a run of marks in
  `tests/guard/notices_plain.rs`, each of which the piece must say as
  the guard does or be listed there as said another way. So each of
  the three stays worded as it is and the table stays pairs of
  strings, or that check fails and says what it couldn't read.
  Nothing in it is escaped, since a person reads it. In a name a bare
  address is broken, so
  the desktop's own server, which links an address begun `http://`
  or `https://`, links none; a server that links a bare host is not
  stopped. A tool's last words keep their address, its query's `&`
  with it. `src/notices.rs` holds both.
- **Pains.** The account's guard says a disk past its bound into the
  count the agents' harness keeps of a machine's own pains, which
  tells a session once one recurs: until the guard did, a disk past
  healthy was found by whoever read its journal. At the step that
  first reads a disk past healthy (filling, nearly full or critically
  full) it runs the harness's `scripts/own-pain.ts met failed
  disk-bound "A disk past its bound"`, fixed words with no number and
  no disk in them, and journals a `pain` line of the disk and its
  band, so the account's own record says when it spoke; whether the
  count kept the line is the script's to say. It is said once: not
  again while the disk stays past healthy, however deep it goes or
  eases, and again only after a step has read the disk healthy and
  clear of filling by the margin a band is left by, 1% of the disk
  («Bands»). No clock re-arms it, and a disk that crosses that margin
  both ways is said at each leaving. A guard holds a band to the
  margin only from its own last look, so which disks are past their
  bound is kept in its state (`past-bound.json`), by where each is
  mounted, as its memory keeps a disk, and never by a device's number,
  which a boot moves; and a disk leaves that set by its room and not
  by its band alone. So a guard started again, as each switch starts
  one, says nothing of a disk the last one said, and one that reads a
  disk within the margin as healthy holds it past its bound still. The
  set is kept unflushed and only as it changes; one that won't read is
  read as empty and one that won't write is said once, either costing
  a line said again and nothing else. Two disks leaving healthy at one
  step are one line, the deeper one journalled, and a guard first
  started with a disk already past healthy says it once. It is said
  on the bands the step just read, before any survey or pass, and the
  step waits for nothing: the command runs on a thread of its own by
  the guard's own runner, in a group of its own, ended past ten
  seconds and at the guard's stop, one at a time, a pain met while
  the last is still being said dropped. A script that fails, a node
  or a thread that won't start and a keeping refused are each a line
  in the guard's log and never a step's failure, and none is tried
  again while the disk stays past healthy. Where the script is no
  file nothing is said or journalled and no disk is kept as past its
  bound, so the first step to find one says what is past its bound by
  then; the script is looked for only at a step a disk left healthy
  at. The config's `pain` names
  the script and its node, for the account's guard alone: the
  machine's runs as root, for which the count keeps nothing, and
  `check-config` refuses it one. `home.nix` gives both on Linux where
  the account has the harness: the script in the account's own
  install, and a node started by `systemd-run` in a scope of its own
  in `background.slice`, outside the guard's unit and its memory
  marks, each program named by its store path. A Mac's guard is given
  none yet: it would take the same setting with node run as it is,
  there being no slice to start it in, and nothing has run the script
  from a Mac's guard. With no `pain` the guard keeps, runs and
  journals nothing of one. `src/pain.rs` and `src/daemon/pained.rs`
  hold it.
- **A Mac.** The same daemons run under launchd, asking macOS through
  `crate::sys`, which is `linux.rs` or `macos.rs`. The machine's job has
  sh wait for the store's volume (`/bin/wait4path /nix/store`) and then
  become the guard, and home-manager puts the same wait before the
  account's: launchd starts a job at boot before that volume is mounted,
  and a program it can't find it tries no more, which left a machine's
  guard down after a restart until the next switch (2026-12-17). A job
  whose store never mounts reads as running, under sh, with an empty
  log. Each job raises launchd's soft limit of 256 open files to 8,192,
  since a walk holds a folder open for each of up to 128 levels and a
  removal one for each of up to 256, and a deep removal alone would
  meet it; a command typed in a shell keeps the shell's limit, which is
  why a walk goes no deeper. The guard's cases
  run by plain `cargo test` in a Mac's shell want that limit raised first
  (`ulimit -n 4096`): the test program runs them on every core at once,
  and under 256 a case that makes a file is refused now and then. Nothing hears who opens a
  file there without Apple's entitlement, so no older build is dated or
  offered; nothing freezes a writer yet; there's no scope for a linking run;
  and Time Machine's local snapshots are thinned once nearly full.
  The machine's guard takes the build folders a Nix build that died
  left, as on Linux: a build user owns their files, so no account can.
  A folder is named by the process that made it, and a Mac hands a
  number out again within the day, so one stays only while the process
  of that number is one of Nix's and began before the folder did.
  Where an installer manages Nix, nix-darwin's settings aren't that
  Nix's, so the folder is taken as Nix's default: a machine that moved
  it names a `nix-builds` source of its own. A build folder the journal
  says stayed since a process works in it is one the number called dead
  and the look before the taking caught.
  macOS keeps no stall averages, so room is the kernel's own word on
  memory: a listing that can wait needs 35% free, as `memory_pressure`
  prints it, at the normal level; dedupe waits out a warning; critical
  is overloaded. The disk's stalls go unjudged there.

## What Routine Work Waits For

Upkeep, the store's routine listing, deduplicating and the night's
count wait for the charger, since a battery is the person's.
From the first step taken as off the charger the status says what
routine work waits for (`routine`, with `waits_for`: the charger, on one,
power saving to end, and off one saving power, both), and
`disk-guard status` says it in a line (`src/cli/reads/waits.rs`).
The wait is bounded: a laptop opened only off the charger would
otherwise have no upkeep and no count for as long as it was. Three
days after the machine's last spare moment on the charger, kept in
its memory as `spare_at` and counted from a
guard's first look where it remembers none, upkeep goes on a
battery over half where no upkeep pass has ended for three days
(`upkeep_ran`), and so does the night's count, in its hours, where
none has ended its night for three days; each then waits three
days again, not its own six hours or night, and the charger's
coming starts the days over. What makes upkeep due at once waits
those three days too: a new boot off the charger brings none. The
days are the wall clock's, asleep or off included, so a laptop
shut three days on its charger and opened off it is upkept once,
ten minutes in. A spare moment dated ahead of the clock is kept,
for a clock that read early and is put right, and the days are
counted from the look that found it so (`spare_found`) for as long
as it is; an upkeep or count dated ahead is as none. The status
says since when the bound has let them go (`bound_since`), off the
charger and not saving power only: saving power holds both on a
battery as on a charger, with no bound. The store's listing, its
read after a count the bound let run among it, and deduplicating
still wait for the charger.
`src/daemon/routine.rs` holds the bound and what the status says.

## A Path That Comes Alive Under a Delete

A dead store path can come alive between the listing and its
delete: a build makes something that refers to it. Nix then
refuses the whole delete and names one such path after "Cannot
delete path". The guard knows the path by that name, whatever
words follow: Nix says it is still alive, and a later Determinate
Nix says what refers to it or has it in use. Where the path is
one the delete gave, the guard passes it over and runs the delete
again for the rest, up to three times a delete; a refusal naming
any other path is a failure of the delete, said with Nix's words.
Nix deletes no path while one outside the delete refers to it,
dead or not. So what a path left out of the batches refers to is
left out with it: one the system refused, one written since the
listing, or one held alive. Offered alone it would be refused at
every listing. `src/daemon/revived.rs` holds what is left out.

## An Install Git Tracks a File In

A folder named `node_modules` beside a manifest and a lockfile, or
a `.venv`, reads as an install a package manager made, which the
guard empties once idle. A repository can track a file under such
a name, a test's fixture most often, and emptying that leaves the
checkout holding work not committed for good. So before an install
is offered the survey asks whether git tracks a file in it, or
tracks it as a repository of its own, and passes over one it does.
Git is asked once for a checkout in a survey, of every folder in
it named as an install is, staged files included, and nothing is
believed past that survey: a pull or a switch brings in what the
last answer never named. Where git reads no repository in the
folder or above it nothing is tracked; a git that fails, runs out
its time, says more than a mebibyte or can't reach a cut tree's
repository gives no answer, and every install of that checkout is
kept. Kept too are an install holding a `.git` of its own and a
folder of a name git is not asked of. A folder's spelling is
compared with git's whatever the case of its letters, for a disk
that folds case. Git is asked with `core.fsmonitor` off: with it
on, git runs a command the folder's own configuration names, and
the guard asks of folders nobody ran git in. A build's `target`
is not asked of, and an install kept for want of an answer is said
nowhere yet. `src/finished.rs` holds the ask.

## Where the Power Is Read From

Routine work waits for the charger, so a wrong reading of the power either starts it
on a battery or leaves it waiting for good. The loop keeps what its last look took of
the power and weighs each new look against it.

- A reading that fails says nothing new. The guard goes by the last look it took, and
  takes a machine as on the charger only where none ever read. Before, one failed look
  read as a desktop on mains and started upkeep, the night's count and deduplicating on
  a battery. The loop says why a reading failed once, on its journal, since a reading
  that goes on failing holds the last power for as long as it does.
- A supply that left between being listed and being read, as a headset's battery does,
  is passed over, where it used to fail the whole reading. A battery whose charge won't
  read is a battery still, with no charge to say. A supply whose kind won't read for
  any other reason fails the reading.
- A Linux machine with no battery is on mains whatever its supplies read. A desktop's
  USB port that can give power shows as a supply of the system's, offline for good, and
  read as off the charger it kept routine work waiting for ever. A Mac on a UPS still
  reads as off the charger with no battery, since `pmset` says so itself. A Mac's
  reading gives `pmset` five seconds and then kills it, as its desktop's commands are:
  asked with no bound, one that wedges would hold the step and every pass with it.
  Known and left: one the kill can't end holds the step until the kernel lets it go,
  and a step that also asks whether power is being saved may wait ten seconds.
- One look that reads the charger come or gone is doubted until the next agrees. Gone,
  because a dock or a USB supply settling its contract anew reads so for a moment, and
  that look stopped a count or a deduplication under way, the deduplication to begin
  again from its start. Come, because a system battery the kernel takes away for a look
  reads as a machine with none, on mains, and routine work loses nothing by waiting one
  look more. The charger's going is doubted only within half a minute of a look on it,
  so the first look after a sleep or a long pass is taken as read. A look that fails
  after a doubted one takes the charger's going and never its coming.

So the status says what routine work waits for from the second look off the charger
where the charger has just gone, and the guard acts on a charger plugged in one look
later than it reads. A reading that alternates at every look stays as it was first taken.
`src/moments.rs` holds what a look takes of the power, `src/linux.rs` the reading, and
`src/serve.rs` the loop that keeps it.

## A Disk Counted by Walking

A Btrfs disk is counted by its trees, which say what every subvolume holds alone and what it
shares. A Mac's disk keeps no trees a count could read, and neither does a Linux machine's
disk of another kind, as ext4. There `sudo disk-guard account --count` walks each class's roots
a folder at a time and lays every file's bytes to the class whose root is nearest above it.
`src/walked.rs` holds the walk and `src/walked/opened.rs` the machine's own folders, opened
through no link. A Mac's reading of a folder is in `src/walked/bulk.rs`, parsed by
`src/walked/records.rs`, and a Linux machine's in `src/walked/stat.rs`. Where a machine asks
for it (`account.walks`), its guard walks such a disk by night too, as a Linux machine's counts
a Btrfs one: `src/counting/either.rs` is the one count the command and the night then both
ask. Unasked, no guard counts such a disk by night, so it is counted only when asked; where the
night counts a Btrfs disk beside it, a walked count is let go thirty days on, as any disk's not
counted since is. A Mac's guard counts by night as a Linux machine's does, in the same hours,
on the charger, under the same lock and holds, on a thread it lowers to the background band
alone. It declares no classes of its own, so it counts nothing until its machine declares
some and asks for the walk. No night has been run on a Mac: its count by hand is what has.
Two things of a Mac's night are known and unmended. Its hours are the night's
(`account.hours`), which a Mac asleep through them never meets, so a Mac that asks names
hours it is awake in, or none. macOS keeps parts of a home, as its Documents, from a program
its person hasn't let in, and the guard the system runs may be one where a count by hand from
a terminal isn't: what a night's walk is refused it says unread, and its count takes the
place of a fuller one made by hand. A walk holds a folder open for each level it is deep in,
up to 128, of the 8,192 a Mac's job starts the guard with; a count by hand has its shell's.

- **What a file takes.** One call to macOS answers for many entries of a folder: what each file
  takes of the disk, what of that it holds alone, and which clone it is a copy of, which no
  stat says. No file is opened or read, and no folder is opened through a link. The same answer
  says of a folder whether it is kept elsewhere, as a cloud's folder not yet brought down is,
  and whether a filesystem is mounted on it or would be at its first opening. A walk opens none
  of these that it meets beneath a root: listing the first would fetch it, and opening a mount
  whose server is gone waits as long as the mount does. A folder kept elsewhere holds nothing
  of this disk and is passed by unsaid. What is mounted is asked after in the mounts the kernel
  lists, by the folder's path as the kernel spells it, which asks nothing of the mount. A root
  is opened by its name, a folder at a time from the top, since nothing lists it first, so
  three things stand before that open. The kernel's mounts are read, and a root on or under one
  served from elsewhere, as a network's share or a folder mounted when first opened is, is
  never opened (`pool::served`): a walk leaves it out without a word, as it leaves any other
  disk's root, and a count asked by hand of a path there is refused and says why. The walk's
  thread asks the kernel to fetch nothing for it (`src/macos/fetching.rs`, by a call the guard
  declares itself), so a root kept elsewhere, or under a folder that is, is refused by the
  kernel and said as kept elsewhere. And a folder just opened is looked at before it is listed,
  so one sent away since its listing was read is said too. The one look that places a root for
  a night, or takes the path a count was asked of, goes by the same two: no mount served from
  elsewhere is opened, and nothing is fetched by the open, after which its thread is left as it
  was. A path typed for a count by hand is resolved first, which asks after each folder on the
  way by name: the path as typed is held to the mounts before that, and nothing is fetched for
  the command from there on. Four things are still asked by name: a mount made after the mounts
  were read; one the kernel calls the machine's own though what it reads from isn't, as a disk
  image kept on a share; a path typed through a link that leads onto a share, which resolving
  it follows; and the path a walk's count was made of, which a Mac's account asks its disk of
  each time it is read. A mount is matched by the root's path under either name of a folder on
  the data volume, which a Mac reaches from its root too, and whatever the case of its letters
  from A to Z, and no further: a root declared in other letters than the kernel's spelling of
  its mount, as an accented letter in another case or composed another way, is opened, and on a
  disk that tells case apart a folder named as a share's mount in another case is left out with
  it. None of this has met a cloud's folder or a mount whose server is gone: the kernel's
  answers are held by cases, and what it does then isn't.
- **On Linux.** A folder's names are listed and each asked of by name through the folder held
  open, never past a link: a file takes the blocks the kernel says it holds. No stat says which
  files share bytes, so a file of several names is counted once and nothing else is: where the
  filesystem lets two files share bytes, as ext4 doesn't, they are counted in each, and the
  count's first note says so. A name gone since its folder listed it holds nothing and isn't
  said. A folder another filesystem is mounted on holds none of this disk's bytes and is passed
  by unopened, as a Mac's walk passes one: an open would mount what waits to be, and would wait
  on a mount whose server is gone as long as the mount does. Each name is asked of without
  mounting what waits there to be mounted (`AT_NO_AUTOMOUNT`), which `statx` does unless told
  not to, and of what the kernel has in hand (`AT_STATX_DONT_SYNC`), so the name a share is
  mounted on, or would be at its first opening, is answered without its server; a disk of the
  machine's own answers the same either way. A machine's test holds the first, a folder that
  mounts when first opened lying beneath a walked root and left unmounted by the walk; no case
  can hold the second against a server that is gone. A root is opened by its name, so the
  kernel's mounts are read first, as on a Mac (`pool::mounts_of`, from `/proc/self/mountinfo`):
  a root on or under one served from elsewhere is left out as another disk's and never opened,
  and a count asked by hand of a path there is refused and says why. Served from elsewhere are a
  network's filesystems, a folder mounted when first opened until what it waited for is mounted
  over it, and every mount a program serves through FUSE, whatever that program reads from,
  since nothing says what it waits on; a disk read through FUSE as a block device, an overlay
  and a virtual machine's own disk are the machine's. A mount is matched by the root's path as
  spelled, a `..` in it taking back the name before it, and the look that follows stops at a
  link anywhere on the way (`RESOLVE_NO_SYMLINKS`), so nothing beyond a link is asked after:
  such a root is passed over as reached through a link. A count asked by hand resolves the path
  typed once it is refused as spelled, so one typed through a link that leads into a share is
  followed there and waits with it, as a command at a terminal may. The list is read as bytes, a
  mount's place being any name. A kind of filesystem not named here is taken for the machine's
  own and opened, the kernel marking no mount as served, and a mount is taken as covered by a
  later line at its place, which a mount moved beneath another would belie. The night's one look
  that places a root goes by the same list, and says once of each root it leaves out so that it
  isn't counted by night, with its mount: a program's mount is refused as a share is, and a root
  a walk counted until then would else hold nothing with no word. The account's own look at a
  kept count's path doesn't go by the list. A Btrfs disk whose trees can't be reached, as where
  `/sys/fs/btrfs` isn't mounted, is refused and never walked in their place. What follows of
  clones is a Mac's alone.
- **A folder once.** A folder is known by its filesystem and its number there, never by its
  name. One filesystem mounted at two places, as a home folder a machine also keeps beneath its
  data disk, gives every folder in it two names: the walk goes into each once, where it first
  meets it, and a note says how many it didn't walk again and the first. What a mount covers
  under the name met first is so walked under neither, and stays in what no class counted.
  A root, a folder or a file, is known the same way: the walk stops at another class's root
  by whichever name it comes to it, and a root that is another root by another name is said
  and counted at the one declared last, as the trees' count of a Btrfs disk lays it; one a
  class declares twice is said and counted once. Each root is opened once, before any is
  walked, so the folder a walk stops at is the one walked, whatever is put at its path since.
  Knowing the folders costs some twenty to forty bytes of memory a folder walked. A number
  names a folder only while the folder stands: a filesystem that gives two folders one
  number, as an overlay of several may, or gives a folder made during the walk the number of
  one removed since it was walked, has the second left out, and the note counts it without
  telling it from a second mount; one numbered as a root is passed by unsaid. A swap file the
  kernel lists is known by its number too and laid to no class, beneath a root by any name
  or declared as one, since the account says swap files as a class of their own.
- **A clone's bytes once.** What a clone's copies share is laid once, to the class and the item
  whose copy the walk meets first, and grows to the most any copy shares. Classes are walked in
  their names' order and a folder's entries in theirs, so it is the same copy every time. A
  clone is known by its filesystem and its number, as a file of several names is, which is
  counted at the first.
- **A copy written to.** macOS makes a copy that is written to a clone of its own, and it and
  the file it was copied from then each say they hold less alone than they take, with nothing
  to say they share the rest with each other. Laid to each, that rest would be counted twice,
  so it is laid to no class and stays in what no class counted; a note says how much of each
  class it is at most.
- **What the figures mean.** A class holds what the walk met, once. Bytes a file shares with a
  clone under no root are counted too, and what deleting a class would give back isn't said: the
  count's first note says so every time, and a Linux count's says its own. Nothing is said as
  shared, within a class or between classes.
- **What can't be read.** A root the walk can't open or can't list, one that is a link or
  reached through one, one that is neither a folder nor a file, and one its folder lists under
  another spelling than the one declared, is named in a note with why, and a class none of
  whose roots was read is left out, so its bytes stay in what no class counted and never read
  as nothing. What can't be read beneath a root is counted and the first named: its class
  holds more than is said. A file that doesn't say what it takes is such a one, and an answer
  that ends before what it says it holds fails its whole folder. A root that doesn't open as a
  folder, a link, a file or one that isn't there, lies on the disk of the nearest folder above
  it that opens, and is said or counted on no other; one that isn't there holds nothing.
- **Which disk.** A root's disk is asked of the folder the walk holds open, never of its path,
  so nothing put in a path's place while the walk runs is counted as this disk's. A class whose
  every root is on another disk is that disk's to count and isn't said here; a disk no class
  has a root on isn't counted at all, and the command says so. The trees' count of a Btrfs disk
  still names every declared class, one rooted on another disk at nothing. The count holds
  open the path it was asked of, asks of that handle whether the disk is Btrfs, and walks
  the handle's disk: asked by name twice, a name aimed at a Btrfs disk between the two would
  have that disk walked and its trees' count replaced.
- **Whose count.** A disk that isn't Btrfs is known by its device's number, which a restart may give
  another disk. So a walked count keeps a path of its disk, and the account says the count only
  while that path is found on the disk asked about. The path kept is the topmost folder above the
  one the count was asked of that is on the same disk with every folder between them: an account
  read as anyone finds the disk again only through a path it can reach, and a root may lie in a
  folder only its owner opens. That folder is where the disk is mounted, which is there on the disk
  beneath when its own isn't: where a restart hands a disk's number to the disk its mount point
  stands on, the one that was mounted there being gone, its count is said of that disk until a count
  of it is made. After a restart that moved the numbers it says in one sentence that a count kept
  under this disk's number is set aside, where it would have said another disk's classes as this
  one's at that count's hour, until root counts the disk again. A count whose path is gone since, or
  closed to whoever asks, reads the same way; one kept before counts kept their path is said as it
  was. On Linux the path is asked through no link, as the walk that made the count went through
  none: asked by name, whoever owns a folder on the way to it would say which disk's count this is.
  A Mac asks it by name, through any link on the way.
- **Where it stops.** At another class's root, which is walked for its own class; at another
  disk, whose bytes are that disk's; at another volume of this disk, which is said as unread
  with the word to declare it as a root; and 128 folders down, each folder on the way being
  held open.
- **One count of a disk at a time.** A walk holds its disk by the lock a count of a disk's
  trees holds its own by, a file beneath the state folder's `account`, so a second count of
  the disk is answered that one is under way and walks nothing. The lock lies in a folder of
  the disk's own there, which a walk keeps nothing else in and which stays once asked of,
  whether or not a class had a root to walk: a lock taken away could be held twice.
- **What it keeps at once.** So that no tree an account makes beneath a root grows the guard
  without end, a walk keeps eight million files of several names, clones and folders in mind
  and holds two million entries of folders listed: those of the root it walks and of each
  folder on the way down from it, a root at a time. Both count entries, not bytes: some
  hundreds of megabytes on a disk as disks are, past a gigabyte only where every entry is a
  clone or bears the longest of names. Past the first, what a file of several names holds or
  a clone's copy shares is laid to no class and a folder isn't walked into; a folder wider
  than the room left to list it isn't listed, the note saying the room there was. The
  count's notes say each apart: how often and how much at most, or how many folders and the
  first. A swap file whose folder is wider than a walk lists is said as counted in its class
  too.

For such a count the account's `runs`, `subvolumes` and `read` say the files counted, the roots
given and the roots read.

[1]: ../disk-account/AGENTS.md
[count]: count.nix
[darwin]: darwin.nix
[home]: home.nix
[nixos]: nixos.nix
