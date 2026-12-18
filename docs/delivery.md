# Delivery

How a change gets from a branch to Joel's screen quickly, and the habits
that keep it quick for every session sharing the builders. [testing.md][1]
says what each check proves and where a case is proven; this says how to
spend them. Every rule here comes from a day the cycle went slow.

## The Targets

They're measured from the raw records: `nix-offload/there.jsonl` under
XDG's state folder for every build sent to a builder, `nix-offload/runs.jsonl` for
each `there --run` sent to a lent builder, as it ends, whether or not one answered (its
program's name alone, never its arguments, which a passing run's kept pass still
holds), the lent builder's
`changed-checks/runs.jsonl` for each evaluation, and the merges on main.

- Merge to on: a median under 18 minutes from a merge to the switch that
  puts it on the machine. The follower keeps switches 30 minutes apart,
  since on 9 November the launcher stopped taking keys after five shell
  restarts in half an hour, so a merge waits 15 minutes on average for
  the next. The target goes back to 8 once the launcher is shown to
  survive repeated restarts and the spacing can shrink while Joel is away.
  A merge whose every running file lies in the harness's folders that no
  system builds from (its extensions, host, skills, docs, packs and
  verbs) is left out and counted apart on the card: a switch brings a
  session none of it, and the hour judges it by the harness installed.
- Last commit to merge: a median under 20 minutes for a change outside
  [`must-run.txt`][2]'s areas.
- A VM run's wait for a builder: a median under 2 minutes.
- The machine Joel uses: CPU pressure over five minutes under 15% from
  agents' work.
- The net: a merge that breaks a check, a VM test or any other, is caught
  within an hour of landing, so a round runs as many tests at once as the VM builders hold.
- Memory: no machine-wide out-of-memory kill for a week, and swap rarely
  touched. Sessions that only wait are parked or ended rather than held.
- Runs and tokens per landing: falling week on week, each group against
  its own last week, since landings differ too much in size to compare
  across groups.

Every hour the figures go to whoever steers the work as one short card:
the medians and p90s above, the VM wait, the machine's load, runs and
tokens per landing, the sessions open and the memory they hold, and the
top bottleneck with its owner and fix. A missed target raises an alarm the
moment it is missed, not at the next card.

The watch runs outside every session, so it outlives the one keeping the
cycle fast: [cadence][5] writes the hour's card to
`~/.local/state/cadence/card.txt` every five minutes, asks that session
once about each missed target, and asks the orchestrator above it when the
session doesn't answer within twenty minutes or is gone for ten. When no
card has gone for 65 minutes, cadence sends the orchestrator its own rather
than ask, since asking waits on the session's turn.
`jitsusama.cadence.watcher` and `jitsusama.cadence.orchestrator` name them by
their mesh addresses; with neither, it writes the card alone.

Each Friday at 18:00, `cadence review` sends the orchestrator, and the
session `jitsusama.cadence.owners` names for `review`, the week's noise
and blind spots. Noise is, by sender, the notices, looks, landings and
messages nobody acted on or that came again. Blind spots are pains Joel
had in an area no reading from his side names, axes with no reading from
his side, and readings in spec in an area his pains named that week.
Last, it holds the newest day's figures against the day a week before,
saying which moved by more than a fifth and their floor.

Where one session leads sessions fanned out over other machines,
`jitsusama.cadence.fanOut.lead` names it and `cadence fan-out` reads,
every ten minutes, what slows them from outside their own work: a
machine over its room while they work on it, a seat asked for and not
seated ten minutes on, an answer waited on from outside the lead's
orchestration, and the records `fanOut.copies` holds of shared machines
booked, heads waiting on a reader and changes that share files. Given
`fanOut.merges`, a table of their merge requests, it also says a request
that stands in the queue forty minutes with nothing left to approve, and
one refused and left thirty minutes with no new head. Given
`fanOut.runs`, the table a run road's placer keeps of the runs asked of
it, it says an ask still waiting for a room ten minutes on, and one
refused, with the road's own words. It reads records
and asks no session anything. Each thing is said once for its
spell, to the session leading the one slowed, and to the lead only where
it costs three or more; it says nothing while nothing slows them.

It keeps the sessions up too. Given `jitsusama.cadence.revive.restart`,
the words that start a session, each tick first starts again every
orchestrator and every orchestrator's session whose pi died, on its own
log, puts its window back and tells the orchestrator. An orchestrator is one
named, or one with none above it whose presence says it heads an
orchestration or that another session names, gone or running. A session whose pi
ended on purpose, by quitting, as `mesh_end` on its own address has it do, or by a signal,
as pi's own record of the session says, or whose quest is done, stays down, and so does one a boot
ended, its pi last running in an earlier boot: Joel reopens those when he
asks. On 2026-11-07 a harness
install killed 22 sessions as they reloaded between 01:09 and 01:52, and
each was started again by the next tick or sooner. One started three times in an hour is
left down and reported, since something kills it as it starts. A session a
holder still holds, its pi parked, is left to wake in its own window, since
one started beside it would write the same log. Before a session is
started again, every kitty window left showing it dead is closed, its gone
holder's or one the harness marked as the session's with no pi under it,
so a restart replaces a window rather than adding one. Nothing is started until
the desktop has been up 15 minutes, since before sign-in there is nowhere to
open a window.

On 2026-11-05 the last commit to merge took a median 41 minutes from 17:00
to 21:00 against 6 from 06:00 to 12:00, and a subtests run that takes 3
minutes on a quiet builder took 30. The builders were full, and most of what
filled them was runs that told nobody anything new.

## Spending the Builders

- A VM test runs whole before a merge only when `merge-net needs` names
  it. Otherwise the subtests that reach the change run, with
  `run-subtests --there`, and the net runs the rest after the merge.
- A test failing on main fails on every branch. Before reading a failure
  as the change's own, look for it in the net's results and in
  [quarantine list][3], and never run it again to see main's failure
  twice: on 2026-11-05 two tests failing on main failed in 43 runs, about
  18 hours of runs end to end, across 13 trees.
- A run isn't sent twice for one commit. A pass is kept and answered
  without building; a failure is read from its log, fixed, and the fix
  sent. That day 42 VM runs repeated an earlier run's commit and tests.
- Evaluation leaves the machine. `changed-checks` sends its whole run
  unless asked `--here`; a bare `nix flake check` held 24.5 GB beside
  Joel's work on 2026-10-25. The net's `nix eval` of one test at a merge
  goes through `nix-offload there --run` too: on 2026-11-11 four at once
  here held 3.4 GB while a search ran.
- A machine in the cloud builds for itself. One with
  `nix-offload/builds-itself` in XDG's config folder runs `nix-offload
  there --changed` and `there --run` where they're asked, in a checkout
  of the commit as a lent builder's shell makes one, and keeps the pass,
  so `merge-net ready` reads it there and the net's evaluations run there.
  What it asks of `nix-offload there` to build, it builds as `--here`
  would. Four gates evaluate there at once, as a lent builder took four
  of one machine's: with no turn, a gate that took nine minutes alone
  took 14 to 33 beside three more, and each gate's evaluations hold 25
  to 68 GiB that no slice bounds. A gate gives its turn back once it has
  evaluated its tree and its base, so what it builds after, which the
  store's daemon bounds, keeps no gate out. Checks it must then build
  from the flake, their derivations gone from the store, are evaluated
  outside any turn: one evaluator over all of them, and one more for
  each check built alone, six at once, 1.4 to 4 GiB for a VM test and
  unmeasured for a gate's whole list. A store that collects beside the
  builds takes those of every gate building then. A gate whose changed-checks
  says nothing of having evaluated holds its turn to its end. A fifth that builds nothing
  (`--name-only`, as `merge-net needs` and the net's comparison ask)
  isn't run and doesn't wait: it ends 75 at once, saying where to take
  it, which is the first line of the machine's file where it has one.
  A run that builds, with `NIX_OFFLOAD_WAITS_HERE=1`, waits its turn
  instead, as the merge train's candidate, `merge-net ready`'s run again and
  main's keeper are: no session reads their words to take them
  elsewhere. While it waits a run that doesn't wait is turned away
  though a turn is free, so the next turn let go is the waiting run's.
  It says which
  runs hold the turns, by pid and for how long, as it starts to wait
  and each minute after, and past an hour
  (`NIX_OFFLOAD_WAITS_HERE_LONGEST`, in seconds) it ends 75 too,
  naming them, so four runs that hang don't stall the train unheard.
  A gate that builds waits too, behind those: changed-checks sets
  `NIX_OFFLOAD_WAITS_HERE=after` for it where its asker set nothing
  and `there --takes` says `waits-behind`, since on 8 December each
  gate that met four held turns ended 75 to a script that read no
  words and was asked again by hand. It takes no turn while a run
  kept to the machine waits, nor while a gate that began to wait
  before it does: each of the first four waiting writes when it came
  into its mark, with its pid, and a fifth takes the mark the first
  to go lets go, with the time it came. Beside who holds the turns it
  says how many waiting behind came before it, by pid.
  A run that doesn't wait is not turned away for those marks: one
  that builds nothing takes a turn that is free as it looks, ahead of
  the gates queued, since needs and the net's comparison read its
  answer within a minute. The gate says as it starts to wait where
  else it could go, and with `NIX_OFFLOAD_WAITS_HERE=0` set by its
  asker it is turned away at once as before. A run so told not to
  wait is turned away while a gate waits behind as well, though a
  turn is free: that turn is the waiting gate's, and declining the
  wait is a way out of the line and none past it. changed-checks
  passes what its asker set on only to a run that builds: one that
  builds nothing waits for nothing, so it carries none of it, and a
  session that set `0` still has `merge-net needs` answered from a
  free turn. On a machine that builds for itself it says so where the
  word dropped was `1`, and a run that builds with `1` is told it
  waits. A base kept ahead is sent `1` whatever was set. The
  variable set to no word asks nothing and is handed to no run, and
  a gate so started waits behind as one that set none does. A
  waiting gate ends
  75 once the program that started its nix-offload has ended, which
  is changed-checks: a deadline or a stop that ends changed-checks
  ends the wait. A script that ends alone and leaves its changed-checks
  running is not seen, and that gate waits, up to the hour, and
  builds. A gate sent `--first` is left as it was, turned away with
  every turn held.
  `--lent-only` alone doesn't wait, as it did until 5 December: a
  fenced session's gate carries it too, and is told where to go.
  `there --takes` ends with `builds-itself` on such a machine, so
  changed-checks, turned away there, says nothing was run and leaves
  nix-offload's word on where to take it standing, where it once said
  to run it here. Each run that waits for a turn or is turned away
  for want of one writes into `stood`, beside the turns' files: in
  `nix-offload-there` under the account's runtime folder, which goes
  at a restart or with the last session of an account that doesn't
  linger, and where there is
  none, as on a Mac, in `nix-offload-there-UID` under the temporary
  folder. A line is the second the run came, the seconds it had stood,
  how it stands, the turns (`here` for the machine's own four,
  `changed` for the eight it sends at once, `changed-HOST` for a
  builder's four) and its pid. A run turned away at once writes
  `away`; one that waits writes `waits` as it begins and `ran` or
  `left` as it ends, so a `waits` with nothing after it still stands
  or was ended as it stood. The runs that stood are the `waits` and
  `away` lines. One that moves on from a full builder to ask the next
  writes none.
  Until 12 December nothing counted them, each said only into its own
  run's log. Past 256 KiB the file becomes `stood.1`. What changed-checks
  keeps of each run's time joins the runs brought home from builders,
  for the daily read. A run it starts ends with it, however it ends,
  and takes its checkout with it.
  Until 4 December such a machine's gate ended 75 with no
  builder lent it, and `changed-checks --here` kept no pass, so its
  changes merged only once the machine that lends had run the gate again.
  The file is declared (`jitsusama.nix-offload.buildsItself`, which says
  where a fifth gate goes), or made by hand where no home is built for
  the machine (`mkdir -p "${XDG_CONFIG_HOME:-$HOME/.config}/nix-offload"`,
  then `touch` its `builds-itself`), and outranks `--lent-only`, since
  such a machine is the builder. A machine going from the hand-made file
  to the option has the file removed before its first switch: Home
  Manager links over a file it didn't make only when the two hold the
  same, so an empty one passes under `buildsItself = ""` and any other
  stops the activation at "would be clobbered", leaving the whole new
  generation unlinked. Going back, by dropping the option or by an
  earlier generation, takes the file away, and the machine sends its
  work off again: with no builder lent it, its gates end 75 saying so.
  What
  it runs there runs as the account that asked, so it goes only on a
  machine whose every session is trusted with that account, never one a
  person's things rest on.
- A machine that holds sessions evaluates no changed-checks run. One that
  builds for itself was taken to be one nobody works at, and a machine in
  the cloud holds sessions all the same: on 2026-12-18 two sessions' runs
  evaluating at once, at 15.8 and 19.9 processors, took one holding 74
  sessions to a load of 99.5. Such a machine says so
  (`jitsusama.nix-offload.holdsSessions`, or by hand `nix-offload/holds-sessions`
  in XDG's config folder, JSON naming `unless` and `says`), and then, where
  it builds for itself, every `nix-offload there --changed` asked on it, a
  gate, a run that only names and one that would wait its turn alike, ends
  75 at once and is told that the machine holds sessions and, last, what
  `says`: where the machine's runs go. One that sends its runs away sends
  them as ever, and a run it couldn't send, or that no builder took, is
  told the same words, not that changed-checks runs it there. On either
  `changed-checks --here` is refused with 77, and a run that wasn't sent
  isn't told that `--here` runs it. A file that is there and can't be
  read still says the machine holds sessions and names no mark, and a
  mark named by no whole path frees nothing: either has a run turned
  away told the file, whole, and that it isn't read as the home module
  writes it. A pass kept for the
  commit is still said again, so one earned where the run was taken and
  laid on the machine is read there. Whether a machine holds sessions
  changes while it's up, so the file may name marks (`unless`), each a
  path whose being there says the machine holds none now, as one kept for
  runs alone and one lent to build each have their own: while any stands
  the machine's runs are its own again, four at once. A run that waited
  for one of the four is asked again as it gets its turn, so one that
  came while a mark stood isn't evaluated beside sessions laid since;
  so is one asked `--here` that waited behind another evaluating there. A
  mark belongs where only whoever fills the machine can write and the
  sessions' account can still see: one that account can lay frees the
  machine for any session, and one it can't reach frees nothing. Whoever
  moves a machine from one mark to another lays the new before taking
  the old away, since with neither there a run that waited an hour for
  its turn is turned away. `there --takes` says `holds-sessions`, last,
  while the machine holds them, whether or not it builds for itself. The
  file binds a session that goes by it, and is no fence against one that
  doesn't: the config folder is the account's own to name. What it asks
  of `there --run` still runs on it. A build that would run on it,
  asked `--here` or given it by a machine that builds for itself, runs
  only while the machine's load over the last minute is under half the
  processors it has online, read as the build would start: at or over
  half, or where the load can't be read, nothing is built and it ends
  75, told the machine, its load and, last, what `says`. A build begun
  is never ended for the load, `--here-when-idle` reads the machine's
  pressure as before, and a build sent to a builder is asked nothing.
  The load is no fence either: `NIX_OFFLOAD_LOADAVG` and
  `NIX_OFFLOAD_PROCESSORS_ONLINE` name the two files it is read from
  in the kernel's place, for the tests, and a caller that sets them is
  refused nothing.
  Six things there are not as elsewhere:
  `merge-net needs` can't compare, so until a pass for the head is laid
  there it names every VM test the change's areas name, where `merge-net
  needs --touched` evaluates nothing; the run `merge-net ready` starts
  again itself ends 75 and is written down as one that didn't pass; a
  tree cut before 18 December 2026 brings a changed-checks that still
  takes `--here`, as does any run with `CHANGED_CHECKS_HERE` set;
  changed-checks reads the word from the nix-offload on its path, so
  where that can't be asked, or was laid before 18 December 2026 on a
  machine that sends its runs away, `--here` still evaluates; a
  `--here` run let through while a mark stood is asked again after it
  waited for its turn and not after it waited for a base another run
  evaluates; and a run that names no `--system` counts the flake's
  checks by name, about a second and 158 MB, before the machine is
  asked.
- A gate is a command of its own. The harness's queue lets a run straight
  to the builder only when every heavy step in its command sends its work
  away, so a `git push` in the same command kept one 18 minutes at place 6
  on 2026-11-10. `nix-offload there --changed` in the tree is the same gate
  and waits behind nothing here; that afternoon a `changed-checks` run
  waited a median 3 minutes for memory it never used.
- A test suite that isn't a Nix check runs on a builder too: `nix-offload
  there --run [--copy PATH]... -- COMMAND` runs it in a checkout of the
  tree's commit, with the store paths it needs sent first. On 2026-11-10
  suites run here held Joel's machine at a load of 99 to 229.
- An agent's cargo never compiles on a machine that says it sends its
  builds away (`jitsusama.nix-offload.sendsAway`, for one Joel sits at).
  A dev shell's cargo is `nix-offload cargo` for an agent, and there
  every subcommand that compiles, a named test, `build`, `run` and a
  test runner included, goes to a lent builder while one stands, else to
  the program the machine names, which runs the commit's cargo on a
  machine elsewhere; with neither, or with the tree uncommitted or its
  commit unpushed, it's refused with 77, saying why, what puts it right
  and where the machine says to go. So commit and push first. A run the
  program handed over whose end never came home ends 69, said as one
  that may still be going and never as one to ask again. `nix-offload
  there --here-when-idle` builds nothing on such a machine either. What
  must touch that machine's hardware is typed so and says so:
  `NIX_OFFLOAD_CARGO=here cargo build`, or `nix-offload there --here`.
  A cargo typed so ends saying the processor seconds it took there, and
  leaves a line in `nix-offload/typed-here.jsonl` under the state folder
  (its subcommand, its session, what it took), so the machine's load can
  be read against what was typed for it. Asked with no such word, what
  changes or watches the files where it runs (`fix`, `install`,
  `insta`, `fuzz`, `watch`) is refused, and a subcommand asked only its
  help or version runs. A dev shell's cargo that is cargo itself for an
  agent there, marked as a run sent there or beside no nix-offload,
  says so.
  On 2026-12-18 an agent's clippy, a crate's 859 tests and its debug
  builds all ran on such a machine, its lender gone since 4 December,
  as 495 processor seconds in an hour.
- Commit before gating. An uncommitted tree's `changed-checks` runs on the
  machine Joel uses, since a builder can only fetch a commit: on
  2026-11-06 one compiled a whole machine's closure there.
- `changed-checks --build` builds every VM test a change moved, whole, and
  no gate asks for it: on 2026-11-06 one run for a change to the shell
  alone held every VM builder for 66 minutes. The one case for it is a
  test `merge-net needs` names whole whose quarantined subtest fails every
  time, which keeps a pass no other way (docs/net.md).
- A flake.lock bump of one input that moves no VM test, by `merge-net
  needs`, is gated by `changed-checks` alone, and so is one moving only
  inputs [`lock-after.txt`][6] names, whose VM tests the net runs after
  the merge unless one moves a machine's initrd, which still runs the boot
  tests first: on 21 November a mycelium bump ran 51 VM tests first, for
  46 minutes across 14 lent builders, though no unit before sign-in waits
  on the node. A broken node can hold off sleep, and a reboot or poweroff
  the account asks for until it is stopped, but not boot, unlocking or
  sign-in. The list is read from the change's merge base, when needs is
  asked against main from a clean tree. A mycelium lock still runs
  `vm-desktop-moves-keep-their-window` first, about four minutes on one
  machine: on 4 December a bump redrew the window a person types in, and
  was reverted ninety minutes after it merged. The other tests
  move rather than go: the net builds them itself after the merge, about
  an hour of its round at the rate below. A second bump of the same input
  that lands before that round ends rewrites the same lock lines, so the
  first no longer reverts cleanly, and whoever merged it fixes it forward
  instead. Every other
  flake.lock change runs `changed-checks` and the VM tests `merge-net
  needs` names, whole, first.

## Waiting

- A long run goes to the background, or to a tool's own watch, and its
  result comes back by itself. Nothing polls a builder, a queue or a
  change in a loop.
- What's done is closed: a session whose work has landed, a tunnel, a
  headless browser, a watch. Each holds memory and cores the next build
  needs.

## When the Cycle Slows

The rule that held the speed goes here, with the day it was learned, and
the measurement that shows it. A rule that no longer holds a number goes.

- A Rust program with hundreds of crates that changes often builds its
  dependencies once, apart from itself ([`modules/cargo/dependencies.nix`][4]).
  On 2026-11-06 the reader compiled 330 crates on every change, 16.6
  minutes before it could reach the machine; it now compiles its own crate
  in 2. A program whose whole build takes a few minutes keeps the plain
  build: the guide's takes 2.3, and moving it would cost the install's VM
  tests.
- The net runs twelve VM tests at once, three builders' room, or the
  count a machine sets as `MERGE_NET_AT_ONCE` (docs/net.md). At four on
  2026-11-06 a round of 33 tests took 85 minutes and filled one builder of
  six, while 13 merges landed behind it untested, finishing 35 runs in 81
  minutes; at twelve the next round finished 29 in its first 33.
- A merge whose build leaves the machine unchanged counts as on from the
  moment the switch finds that, not from the next switch that changes
  something; counting it late made a quarantine look 54 minutes slow.
- Every merge to main goes through GitHub, which signs it with a key the
  machines' allowed signers name. A switch checks only main's tip, so one
  merge pushed any other way stops every switch until a GitHub merge lands
  on top. On 2026-11-18 the merge train's ride, `merge-net ride`, started
  before a switch and went on running the build from before it, which
  pushed its own merges: #5426 at 02:38, and #5460 with #5321 at 02:58,
  all under Joel's key, and the next switch waited past 04:00.

[1]: testing.md
[2]: ../tools/merge-net/must-run.txt
[3]: ../tools/merge-net/quarantine/
[4]: ../modules/cargo/dependencies.nix
[5]: ../modules/cadence/home.nix
[6]: ../tools/merge-net/lock-after.txt
