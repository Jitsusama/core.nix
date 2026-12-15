# The Commit a System Was Built From

What a NixOS machine says of the core its system was built from, for the
node on it to read and tell its peers: the commit, and when this machine
first ran a system of that commit.

| File            | What it holds                                               |
| --------------- | ----------------------------------------------------------- |
| `nixos.nix`     | the module: the commit's file; a step and a unit keep when  |
| `since.nix`     | the step's command, one build for the module and its check  |
| `since.sh`      | that command: one line, written once for each commit        |
| `since-test.sh` | the cases the command and the step are held to              |
| `checks.nix`    | what a machine handed a commit lays, and the command's run  |

A machine takes it by importing `nixosModules.mycelium-built-from` from
the core its system is built on. No role or example imports it: a machine
built in core's own checks would carry the commit under test, differ at
every commit from itself at the commit before, and read as changed by
every change. The check that every module meets the others in an example
holds this one to the opposite, that none takes it.

It is the system's commit and no more. The node and the tools an account
runs may be builds of another core, and say so themselves; nothing here
says the three are one. It is core's commit, not that of a repository a
machine's own configuration lives in, which a system built from one says
in its own `built-from` file ([machines]): a change there alone moves
neither file here.

The flake hands the module the commit it is (`self.rev`) and the second
that commit was made (`self.lastModified`). A core taken by a path, or
from a tree with changes, is no one commit, so the module is handed none
and the machine says nothing. A word that is not forty of 0-9 and a-f
says nothing either, nor does a commit handed with a second that is no
count above nought: a moment with no floor under it could be one an
unset clock read.

## What a Machine Lays

- `/etc/mycelium/system.json` holds `{"commit":"…"}`, laid with the rest
  of `/etc` as the system activates.
- `/var/lib/mycelium-system/since` holds one line, the commit, a blank
  and the seconds since 1970 of the first activation here that found no
  whole line of that commit. Later activations of the same commit leave
  it alone.

The moment is written after `/etc` is laid. Between the two a node meets
the new commit with the old commit's line, and reads that as no moment
said. The line is written beside the file, synced and renamed over it, so
a reader meets the old line or the new one, whole. Its folder is made for
any account to read, since a node runs as one, and is the command's own:
one that is a link, another account's or shared under a sticky mark is
refused as it stands, since root's write would land where an account
chose. The step runs as a machine starts as well as at a switch, and a
line it can't keep is said in the activation's output and fails nothing.

No moment is kept from a clock that reads before the commit was made: a
boot before anything has set the clock would otherwise keep a wrong one
for as long as the commit runs. That activation says the line couldn't be
kept. A unit, `mycelium-system-since`, runs the same command once more in
each boot after `time-sync.target`, so a commit first met by such a boot
has its moment once the clock is set. Where the clock still reads before
the commit was made it ends as a failed unit, which stays to be read
after the boot. A switch doesn't start it again: its activation has run
the command with the clock set. A line the node would refuse, or one from
before the commit was made, is written again.

## What It Doesn't Do

A Mac says nothing: nix-darwin has its own activation, and what a Mac's
system can keep, and where, is not settled here. No check boots a machine
with it; the first machine that takes it is where the step and the unit
are read.

A machine whose `/var/lib` is mounted after its system activates at a
boot, or is emptied at each one, keeps a moment that is lost or covered:
its node then says the last boot, or meets the old commit's line until
the next switch. Such a machine wants the folder kept where the
activation finds it.

[machines]: ../../docs/machines.md
