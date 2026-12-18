# The Disk Guard

A Rust daemon that keeps a machine's disks from filling, taking only what
regenerates, cheapest first, and never what a build or a person is using. It
runs twice: `disk-guard system`, a root service that owns what lies outside
every home, and `disk-guard user` in each account, which owns the home.
[`nixos.nix`][1] and [`darwin.nix`][3] fill in the machine's config, which
[`system.nix`][4] declares and renders for both, and run it under systemd
or launchd, and [`home.nix`][2] the account's. A machine that runs no
guard takes [`count.nix`][7] alone, which counts its disks by a timer.

## How It Decides

How the guard decides, band by band and source by source, is in
[the README][6] beside this, which a session reads when its work needs
it. What a session must hold to is under «Working on It», below.

## Where Things Live

Each source file's opening comment says what it holds. Where a guard's
own files lie on a machine is in [the README][6], under this heading.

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
[7]: count.nix
