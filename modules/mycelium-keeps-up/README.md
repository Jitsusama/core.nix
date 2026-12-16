# A Mac's Mycelium Keeps Up

What keeps a Mac's mycelium node at the newest green with nobody asked:
the Mac builds mycelium's check itself at each green and, where it
passes, asks its own update for the node at that commit.

| File               | What it holds                                         |
| ------------------ | ----------------------------------------------------- |
| `darwin.nix`       | the module: the options and the launchd agent         |
| `keeps-up.sh`      | one look: read the green, build, record, ask, or wait |
| `keeps-up-test.sh` | the cases a look is held to, over stand-ins           |
| `checks.nix`       | what a Mac's agent is given, and the script's cases   |

No signed build of mycelium is made for a Mac, so a Mac takes none as
Linux's machines do: what compiles and passes on Linux can fail on macOS,
and `checks.<system>.mycelium`, built on the Mac, is the only word that a
commit's node runs there. That check ran only when a session started it,
and the Mac's node moved only by a change to its machine repository's
lock. On 16 December 2026 it stood three days behind every other machine
before anyone asked why.

## What a Machine Says

A Mac takes it by importing `darwinModules.mycelium-keeps-up` beside
`darwinModules.update-to-main`, and says three things:

- `jitsusama.mycelium-keeps-up.remote` and `flake`, core's repository as
  git fetches it and as a flake that takes a commit as its next part;
- `jitsusama.mycelium-keeps-up.input`, the input of its own flake its
  node is built from, which it pins for the node alone;
- `jitsusama.update-to-main.follows.<input>` with `asked = true`, the
  repository and its signers, and its primary user among `askers`.

The lock's pin of that input is then only the floor. update-to-main
builds the input at a commit an ask names only where the commit is on its
main, signed by one of its signers, and no older than the pin or than
what the Mac last ran, and it keeps the commit while it is ahead of the
pin ([machines]).

## What a Look Does

`keeps-up.sh` opens with each step. In short: it reads the commit
`refs/mycelium/green` names; a green it hasn't asked for is built here,
niced, four jobs of four cores; a pass is asked of update-to-main once
nobody has touched the Mac for two minutes; a red is built once more at
the next look and kept at the second, with its failed tests' names, until
the green moves. It builds nothing within six hours of its last move or
its last red kept, on battery, with less than 30,720 MiB free under
`/nix` or a memory level under 25, while a cargo runs or while another
build holds its lock.

It builds only a commit the remote's main holds. The ref is a name
whoever may push to the remote can set to any commit, and a build runs
what its commit says, with no sandbox on a Mac that has none. So it
keeps main's commits, with none of their files, in `main.git` under its
state and asks whether the green is among them; one that isn't is a
wait, kept in the record.

## What It Keeps

Under `~/.local/state/mycelium/keeps-up`, within mycelium's own state,
which a Mac's fence hides whole from a fenced command, so none can say a
green passed that didn't or lay a file there that git would run:

- `record.jsonl`, one line of JSON for each `start` and `end` of a build
  (the commit, when, how it ended, the minutes, the disk and memory it
  began with and the failed tests' names), each `asked`, each `waits`,
  once for a commit and reason, and each `red` kept;
- `logs/<commit>.log` and `logs/<commit>.ask.log`, the build's words and
  update-to-main's;
- `asked`, `passed`, `red` and `waits`, a line each, which the next look
  reads;
- `main.git`, the commits of the remote's main, about 50 MB.

A look that finds a link among them keeps and builds nothing, since a
link in a kept file's place would have the look write over whatever it
names.

Apart from them, where any builder may write, is the lock,
`~/.local/state/mycelium-keeps-up/building`: `PID keeps-up COMMIT` while
a build runs. Any other builder on the Mac takes the same file the same
way for a build of its own, made only where none stands and taken from a
holder whose process is gone, so one cargo runs at a time.

What it says at each look is in `~/Library/Logs/mycelium-keeps-up.log`.

## What It Doesn't Do

It tells nobody that it waits: a Mac on battery for a week says so only
in its record. It holds no build for a call: update-to-main refuses the
ask during one, and the build runs niced beside it. It never asks again
for a green it asked for, so a node a person moved back by hand stays
until the green moves. Its ask is a person's as update-to-main reads it,
so the switch itself doesn't wait for quiet a second time: the two
minutes are read as the ask is made, and a switch that takes ten minutes
to build may land under someone who came back. A check that fails for
the network's sake counts as a red, twice, as a failed test does. And no
check here builds mycelium on a Mac or asks an update: the first Mac
that takes it is where a look is read whole.

[machines]: ../../docs/machines.md
