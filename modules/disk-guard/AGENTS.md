# The Disk Guard

A Rust daemon that keeps a machine's disks from filling, taking only what
regenerates, cheapest first, and never what a build or a person is using. It
runs twice: `disk-guard system`, a root service that owns what lies outside
every home, and `disk-guard user` in each account, which owns the home.
[`nixos.nix`][1] and [`darwin.nix`][3] fill in the machine's config, which
[`system.nix`][4] declares and renders for both, and run it under systemd
or launchd, and [`home.nix`][2] the account's.

## How It Decides

How the guard decides, band by band and source by source, is in
[the README][6] beside this, which a session reads when its work needs
it. What a session must hold to is under «Working on It», below.

## Where Things Live

| Path                      | Holds                                                    |
| ------------------------- | -------------------------------------------------------- |
| `src/config.rs`           | the config each daemon reads, and what it refuses        |
| `src/band.rs`, `decide.rs` | bands, the forecast and the moment                      |
| `src/plan.rs`, `pass.rs`  | the order, the windows, and a pass that measures as it goes |
| `src/pace.rs`             | resting between batches, by the disk's own feel          |
| `src/giving_way.rs`       | what a pass ends its rests and itself for                |
| `src/survey.rs`           | each source's candidates                                 |
| `src/survey/`             | what builds and every other kind of source offer, what a workspaces source reads of its sessions and its machine's names, what a survey read, and one narrowed to some folders |
| `src/store_roots.rs`      | the links a tool keeps its builds by, found through Nix  |
| `src/store_holders.rs`    | what keeps the Nix store, its roots sorted into declared kinds |
| `src/store_holders/owners.rs` | who owns each root no kind names, by its link's shape |
| `src/store_kept.rs`       | the store's holders as read of Nix, kept for every account |
| `src/surveyed.rs`         | the last pass's survey, kept a boot long for `disk-guard plan` |
| `src/surveyed/tests.rs`   | its cases of a folder short of room and a plan's reads   |
| `src/state.rs`            | what the guard keeps between runs, each file written whole |
| `src/state/paths.rs`      | a path as those files keep it, and as the status tells it |
| `src/sizes.rs`            | what surveys sized, by each entry's stamp, kept on disk  |
| `src/uses_kept.rs`        | what uses each source, kept whole and by what changed since |
| `src/uses_kept/tests.rs`  | that keeping's cases, which read its private parts       |
| `src/uses_kept/tests/edges.rs` | its cases at the edges: what is said, and what no guard writes |
| `src/marks.rs`            | the targets each walk of a root found, kept for the marks |
| `src/holders.rs`          | what holds each disk, and whose it is                    |
| `src/holders/walks.rs`    | what each place's last walk cost, and whether it rests   |
| `src/holders/owed.rs`     | what a guard owes of a measure, as its memory keeps it   |
| `src/holders/owed/tests.rs` | the cases of what a guard owes                         |
| `src/holders/spaced.rs`   | how far apart measures are where they keep to no hours   |
| `src/subvolume.rs`        | when anything in a Btrfs subvolume last changed, as it says |
| `src/calls.rs`            | whether a call is on, as each account's calls-heard says |
| `src/carried.rs`          | the quests a carry took a session of, by the marks it left |
| `src/disk_reads.rs`       | what a walk read from disk, by its thread's count        |
| `src/disks.rs`            | how hard each disk is written, and how worn              |
| `src/keeps.rs`            | the folders Joel keeps, and why                          |
| `src/parks.rs`            | the sessions the harness parked, and what each still holds |
| `src/pass/lines.rs`       | the lines a pass leaves in the log, and how its seconds were spent  |
| `src/pass/measuring.rs`   | when a pass settles to measure, what that teaches and what stalls   |
| `src/pass/sessions.rs`    | what a pass left only for a live session, and the lines that say so |
| `src/journal/journaled.rs` | a reclaimer that journals each thing it takes           |
| `src/journal/passed.rs`    | a pass's row, made from its report and its seconds      |
| `src/workspaces/quests.rs` | a folder of quests, as the guard and an account each read it |
| `src/workspaces/quests/tests.rs` | its cases of an entry that won't list, and of a frontmatter's fields |
| `src/workspaces/holds.rs` | who holds a broker's trees, as an account reads it       |
| `src/ledger.rs`           | what held each disk over two days, and what grew         |
| `src/swap.rs`             | each day's most swap in use and on the disk, kept 30 days |
| `src/least.rs`            | each day's least use of each disk, kept 30 days          |
| `src/least/keeper.rs`     | keeps those days at each heartbeat, and says when they are written |
| `src/written.rs`          | what each disk was written each day, and its wear, kept 30 days |
| `src/clears.rs`           | the folders Joel asked cleared now                       |
| `src/anchor.rs`           | removal that never leaves its root                       |
| `src/anchor/counted.rs`   | what a size walk counts once, and how it ends            |
| `src/footprint.rs`        | what files take on a compressed disk, read as root       |
| `src/accounting.rs`       | a disk's own lines and what holds its data, by class      |
| `src/budgets.rs`          | what the account is held to, and how far past each it is  |
| `src/counting.rs`         | a Btrfs disk counted from its trees, unchanged ones unread |
| `src/counting/said.rs`    | a count's notes, why one stands down, a night with none  |
| `src/counting/reading.rs` | one subvolume's read: its runs, its parts, when it's full |
| `src/places.rs`           | the class and item a file's runs are counted in          |
| `src/moving.rs`           | whether a balance moves a disk, and a count's watch of it |
| `src/runs.rs`             | files of runs, and the tally that counts each run once   |
| `src/runs/tests.rs`       | its cases of how many stretches a tally holds at once    |
| `src/tree_search.rs`      | what a Btrfs tree search's items say, and the searches   |
| `src/activity.rs`, `locks.rs` | whether something is in use                          |
| `src/host.rs`, `linux.rs`, `macos.rs` | the machine the guard runs on, through `crate::sys` |
| `src/collected.rs`        | what a pass's Nix deletes came to, kept past the pass    |
| `src/linux/pool.rs`       | the Btrfs pool and subvolume a file lies in              |
| `src/linux/procs.rs`      | what `/proc` says of each process and what it holds      |
| `src/proc_files.rs`       | one file of a process read as bytes, gone told from unread |
| `src/procargs.rs`, `pmset.rs`, `memorystatus.rs` | what macOS says, parsed for Linux's tests |
| `src/daemon.rs`, `serve.rs` | a daemon's step and its loop                           |
| `src/daemon/asked.rs`     | the clears asked for, and the collects run for them      |
| `src/daemon/beside.rs` | the disks beside a pass: what it gives way to, and what is held of one a pass gave way to |
| `src/daemon/counting.rs`  | the thread that counts the disks by night, and its standing down |
| `src/daemon/counting/lock.rs` | the lock a count reads under, where its machine names one |
| `src/daemon/counting/night.rs` | a night's count as far as it got, which a pass that didn't end it hands on |
| `src/daemon/counting/roots.rs` | where a count finds each root a machine declares |
| `src/daemon/counting/says.rs` | what the log says as a pass of the count begins and ends |
| `src/daemon/counting/store.rs` | the store's holders read where a night's count is over |
| `src/daemon/deletes.rs`   | how a pass spaces Nix's deletes, and their rest after it |
| `src/daemon/hearing.rs`   | marking builds for fanotify, and what says a path is in use |
| `src/daemon/holds.rs`     | the writers' hold, by a mark or by a call an account hears |
| `src/daemon/holds/tests.rs` | its cases of a mark's age and of what a pass finds     |
| `src/daemon/keeps_now.rs` | the keeps judged again as a pass takes each thing        |
| `src/daemon/measuring.rs` | the thread that measures who holds a disk, and its standing down |
| `src/daemon/measuring/why.rs` | when a measure begins, in its hours or for a clear, and why |
| `src/daemon/measuring/says.rs` | what the log says as a measure begins, stands down and ends |
| `src/daemon/measuring/waits.rs` | what is said of a measure kept waiting, and when it warns |
| `src/daemon/measuring/again.rs` | what the next measure goes by, and what starts its thread |
| `src/daemon/left_behind.rs` | the look for the writers a freeze left behind in their scopes |
| `src/daemon/nix_garbage.rs` | Nix's garbage, generations and linking as the guard runs them |
| `src/daemon/outage.rs`    | what won't read, said as it begins, a day on and as it ends |
| `src/daemon/passes.rs`    | which passes are due, how each runs, and a disk's rest after one |
| `src/daemon/passes/last_pass.rs` | what the status keeps of a pass, and which ends a failure |
| `src/daemon/quest_trees.rs` | the trees the workspaces sources say are spent, held or pinned |
| `src/daemon/routine.rs`   | what routine work waits for, and the three days bounding it |
| `src/daemon/runaways.rs`  | freezing a runaway writer until there is room, and its owners |
| `src/daemon/running.rs`   | who runs as a step reads them, and the disks their open files lie on, each look held as out |
| `src/daemon/short.rs`     | which disks a survey walks as for one short of room, and which are calm |
| `src/daemon/spacing.rs`   | how a long survey spaces the next, and when a held pass could go |
| `src/daemon/status.rs`    | the status file, its heartbeat, and the previews it answers |
| `src/daemon/status/beaten.rs` | the status the beats keep between a step's writes, and what is told to it |
| `src/daemon/status/beaten/kept.rs` | what the heartbeat's thread keeps beside the status, held as out on the guard's state |
| `src/daemon/status/beaten/seen.rs` | what a case reads of who is out, compiled for tests alone |
| `src/daemon/status/out.rs` | a disk a measure is out on, and what is said of it as it is found so, followed out and answered |
| `src/daemon/status/run.rs` | the heartbeat's beats that find the step out with no status reached between them, counted as a run |
| `src/daemon/status/filesystem.rs` | what the status file says of one disk, and the room it is told from |
| `src/daemon/status/weighed.rs` | its cases of a step's word of a disk weighed with the beats' |
| `src/daemon/status/stepped.rs` | its cases of a step out on its own measure, and the status of two disks its cases share |
| `src/daemon/steps.rs`     | the guard's making and its step, and what it resumes after a sleep |
| `src/daemon/survey_says.rs` | what a daemon's own survey says once it ends, in the journal and the log |
| `src/daemon/surveying.rs` | walking a disk's sources for offers, and learning from a pass |
| `src/daemon/swapping.rs`  | what the heartbeat's thread does besides: swap's most, disks' least |
| `src/daemon/tests.rs`     | the cases of what a guard decides that need no guard     |
| `src/daemon/unmeasured.rs` | a disk a step or a beat can't measure: what is kept of it, and what is said |
| `src/daemon/unrecorded.rs` | a writer found frozen with no record: its disk, and when it thaws |
| `src/daemon/watching.rs`   | which disks are watched: each a source's folder or the store lies on |
| `src/daemon/watching/first.rs` | what a disk first watched is named by, what backs it, and what is said of either |
| `src/daemon/who_writes.rs` | what the status says of who writes: who most, and unread |
| `src/daemon/wont_run.rs`  | what the status tells of the commands that won't run     |
| `src/socket.rs`, `vouch.rs` | what the two daemons say to each other                 |
| `src/garbage.rs`, `generations.rs`, `dedupe.rs` | Nix's garbage, generations and linking |
| `src/garbage/`            | running Nix's commands, its refused nix.conf lines left out |
| `src/replaced.rs`, `opens.rs`, `unwatched.rs` | older builds, and the watch that dates them, or a Mac's lack of one |
| `src/opens/folders.rs`    | which folder a mark is on: its handle, and the mount it's reached through |
| `src/writers.rs`, `freeze.rs`, `freezer.rs` | who writes most, and freezing them through systemd |
| `src/desktop.rs`, `notifier.rs` | notices and power saving over D-Bus, or on a Mac |
| `src/dial.rs`             | dialling a bus no longer than a call waits               |
| `src/words.rs`            | the sentences the status file carries for the desktop     |
| `src/cli.rs`, `cli/`      | the command line: reads, acts and the two daemons        |
| `site/`                   | the disk's live page: the account as one outline         |
| `tests/guard/`            | the scenarios, one file per module                       |
| `tests/*.sh`              | the check of `merged-on-github.sh`, over a stand-in gh   |

## The Command Line

It takes the shape every command of ours has from the terminal kit
(docs/commands.md): `--help`, `--format text|json|jsonl` (`--json` for short)
and `--color` anywhere before `--`, and a failure in three parts on stderr, as
`error/1` under `--json`. A bare `disk-guard` reads the status. Each answer
under `--json` names its schema, `disk-guard.<command>/1`, and holds facts in
units its keys name, never a sentence; `journal --format jsonl` streams one
`entry` line each. The machine daemon runs `keeps FOLDER add`, `keeps FOLDER
remove`, `clear` and `thaw` for the launcher's disk piece with `--json` and words Joel's sentence
itself, so the text for a person may change without changing the shell.

Its exits are the kit's: 1 when it couldn't be done or a footprint couldn't be
read, 64 asked wrongly, 65 a file `check-config` refuses, 66 a file or folder
that isn't there, 69 no guard to ask, 75 a daemon already holding that state,
and 78 a config that can't be read or is the other daemon's.

## Working on It

`direnv` enters the flake's development shell in this directory, with cargo,
clippy and rustfmt, and points `TMPDIR` at the account's runtime tmpfs.
`cargo test` runs every scenario in about ten seconds there, and the check
`disk-guard-passes-its-scenarios` runs them again, on `/dev/shm`. On Btrfs
instead, every pass a scenario steps would commit the machine's own disk, or
wait for its commit. Where the checks run, on x86_64-linux, the package holds
no scenarios, so a change to one alone makes no new guard for a machine to
build and restart. What holds a red scenario from a machine there is that
check, which `changed-checks` builds before a merge whenever the guard's
source or a scenario moved, and the net after it: the package no longer
fails to build for one, so a tree nothing gated builds a guard all the same.
On any other system, a Mac and an ARM Linux machine among them, no check
runs, and the package runs them as it builds. A guard built where its code
can't be run, an ARM machine's on an x86 builder, holds none, since nothing
would run them: that machine is warned that nothing ran them, until
`jitsusama.disk-guard.scenariosVouchedSource` names the source its guard is
built from, which the warning says. That source holds no scenario: what
passes them is the machine built on its own system, whose guard is of the
same source with the scenarios beside it. A warning fails
`core.lib.evaluates`; a machine built that way names the source, as the
text its warning gives, once it has been built on its own system and not
before, since its naming it is all that says the scenarios ran. Once the
guard's source moves it is warned again, of both paths. The option is the
machine's word, which nothing checks, and a move of the compiler, of how the
guard is built, or of a scenario alone moves no source.
Its config files are refused by
a guard made for its builder, which holds no scenario whatever that
builder's system, so a scenario's change makes no new config file either.
`nix fmt` from the repository root formats the Rust as it formats everything
else.

- Write a scenario's test first, against the crate's public surface, and see
  it fail on its assertion before making it pass.
- Before trusting a test of a branch already written, break the branch and
  watch the test fail.
- A scenario never reaches the machine's own Nix, systemd or desktop. Any
  config a test steps a daemon with names a fake or missing `nix.bin` and
  `nix.store`, and a system config a fake `dedupe.systemd_run`: the defaults
  name the real ones, and once ran a real `nix store gc` from a test. A
  stub never falls back to a program by bare name either, since `PATH`
  finds the real one: a stub of an unconfined run once ran the real
  `systemd-run`. After
  adding anything that runs a program by default, point the default at a
  script that logs its calls and run every scenario: nothing may call it.
- A test that waits on a thread to show nothing happened gives it time to,
  and fakes are scripts that refuse an argument they don't expect before
  doing anything.
- A test that waits for what a thread or a process does waits through
  `tests/guard/waiting.rs`, by what it waits for, and never gives up by a
  time sized to the machine: a thread at idle priority has waited past
  thirty seconds for a turn on a busy builder. A wait is taken as hung by
  the processor an idle thread was given: while any wait is under way a
  thread of the suite's own works without rest, at idle priority on
  Linux, and a wait fails once that thread has been given two minutes of
  processor time since the wait began, saying what never came. That is
  two minutes on a quiet machine, up to a look's pause more, and as long
  as the same work takes on a busy one. Once one wait of a run is taken
  as hung, every other is at a tenth of that from its next look, one
  under way then as one begun after: a fault that hangs one wait most
  often hangs every case that waits on the same. The thread
  has to work: one that slept between its turns kept its pace while
  working threads starved, and failed a healthy wait on a loaded builder
  on 2026-12-11. Beside work at ordinary priority the thread is given
  nearly nothing, so there the suite never fails a hung wait: from a
  ten-second pause a wait says in the build's log what it still waits
  for, which case waits and where, at gaps that double, and once a gap
  passes the hour that `changed-checks` and `nix-offload` let a build
  be silent, the build is ended with that word in its log; a build
  run by hand with no such limit goes on. A wait the disk holds up is
  measured by
  none of that; the scenarios' check runs on a disk in memory. A wait
  that tells a kill from a child ending by itself keeps its time, since
  there the time is what is told, and where a signal can tell the two
  apart the case reads the signal: what a stopped shell's trap wrote
  says it was let end, and the guard that stopped it runs on a thread no
  case joins and is waited for through `heard`, so one that waits its
  grace out is a wait taken as hung. Two sides that wait on each other
  run through `beside`, which tells each that the other left, by a
  failure too. Still giving up by a
  time, each to become a wait on its event: the waits of
  `tests/guard/collecting.rs`, each `recv_timeout` of the suite, `seen`
  of `tests/guard/opens.rs` and `status_until` of `tests/guard/serve.rs`.
- The scenarios' check, and the package where it runs them, builds in
  Nix's sandbox, at the idle scheduling policy and on a disk other builds
  are filling, so a scenario expects the policy it runs under and never the
  real disk's trend.
- The [disk-account daemon][5] links this crate and resolves it in a lock
  of its own. A crate this crate's own code links, moved in this lock,
  fails that daemon's check
  (`disk-account-resolves-the-guards-crates-as-the-guard-does`) until its
  lock holds the same, so move it there in the same change, as its guide
  says how. A crate only the scenarios link isn't in that lock. A feature
  asked of `serde_json` under `[dependencies]` here is built into the
  daemon too, and shapes the numbers of its records with it.
- A one-shot run of cargo here, a gate's, a council's build or a clippy or
  test sweep, sets `CARGO_INCREMENTAL=0`. Nothing sets it for the run, and
  incremental sessions filled the shared builds folder past its budget.
- A carry's mark in a quest's handover folder is never removed by hand: the
  share carries the removal to the machine that may yet read it.
- Of a store holder's owner, `ended` is a word to read and never leave to
  clear: an owner is told by a path any account may write.

[1]: nixos.nix
[2]: home.nix
[3]: darwin.nix
[4]: system.nix
[5]: ../disk-account/AGENTS.md
[6]: README.md
