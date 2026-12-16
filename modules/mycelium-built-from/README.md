# The Commit a System Was Built From

What a machine says of the core its system was built from, for the node
on it to read and tell its peers: the commit, and when this machine
first ran a system of that commit. A NixOS machine and a Mac say it in
the same two files.

| File            | What it holds                                               |
| --------------- | ----------------------------------------------------------- |
| `nixos.nix`     | the module: the commit's file; a step and a unit keep when  |
| `darwin.nix`    | a Mac's: the same file; a step and a daemon keep the moment |
| `since.nix`     | the step's command, one build for the module and its check  |
| `since.sh`      | that command: one line, written once for each commit        |
| `since-test.sh` | the cases the command and the step are held to              |
| `checks.nix`    | what a machine handed a commit lays, and the command's run  |

A machine takes it by importing `nixosModules.mycelium-built-from`, or a
Mac `darwinModules.mycelium-built-from`, from the core its system is
built on. No role or example imports it: a machine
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
one that is a link, another account's or one other accounts may write in
is refused as it stands, since root's write would land where an account
chose, and so is a line that is itself a link. Each refusal ends on what
mends it: a folder kept on another disk is mounted at
`/var/lib/mycelium-system`, not linked there. The step runs as a machine
starts as well as at a switch, and a line it can't keep is said in the
activation's output and fails nothing.

No moment is kept from a clock that reads before the commit was made: a
boot before anything has set the clock would otherwise keep a wrong one
for as long as the commit runs. That activation says the line couldn't be
kept. A unit, `mycelium-system-since`, runs the same command once more in
each boot after `time-sync.target`, so a commit first met by such a boot
has its moment in that boot. The target is a set clock only on a machine
that waits there for one. Elsewhere it is the time daemon begun, with the
clock where the hardware's, or the last one the daemon kept, left it: a
machine with no clock of its own can then keep a moment that is its last
shutdown's, and one whose clock still reads before the commit was made
keeps none until its next switch.

A switch starts again every unit its targets want that isn't running,
and ends as failed where any unit stands failed. So the unit stays as
run for the rest of the boot, and ends well whatever the command says:
what it couldn't keep is in its journal
(`journalctl -u mycelium-system-since`), and no switch fails by it. A
line the node would refuse, or one from before the commit was made, is
written again.

## What a Mac Lays

The same two files, by the same command with the same refusals. What
differs is what runs the command. nix-darwin runs a system's activation
at a switch alone, and the command runs in the step that follows `/etc`
being laid, among whatever else a Mac's modules put there. An activation
ends at its first step that fails, so one that fails before the command
leaves the commit said with no moment. A launchd daemon,
`org.jitsusama.mycelium-system-since`, runs the command once more as it
is loaded, which is as the Mac starts and at each switch that brings
another commit, and keeps the moment then; what it says is kept in
`/var/log/mycelium-system-since.log`. A node that reads a commit with no
moment says the commit and no moment, never a wrong one.

The command's cases (`since-test.sh`) passed on a Mac on 16 December
2026, against the command as that Mac built it from core 2dcf2643, on
its own file system. Nothing runs them on a Mac again, so that pass is
of that commit's command and no later one's. They are run there by
hand, as `PATH=COREUTILS/bin:$PATH BASH since-test.sh COMMAND`: COMMAND
is the built `mycelium-system-since`, COREUTILS the coreutils its
wrapper names, and BASH a bash of version 4 or later by its whole path,
as `/run/current-system/sw/bin/bash` on a Mac whose system installs
one: macOS's own, which a bare `bash` may find first, isn't. The cases
count lines and read modes as GNU's `wc` and `stat` answer, which
macOS's own don't. Unread on a Mac until the first one takes it: the
activation step's cases; that `/var/lib`, which a Mac may lack, is made
as the command expects; and that syncing the line and its folder ends well in
an activation. macOS's sync
hands the line to the drive and doesn't wait for the drive to write it,
so a power cut may lose a line just written; the daemon writes it at the
next start, with that start's moment.

## What It Doesn't Do

No check boots a machine
with it; the first machine that takes it is where the step and the unit
are read, and where `systemctl list-dependencies --after
time-sync.target` says whether anything there waits for a set clock.
The command reads its folder as its run begins: one swapped while it
runs is not held, and under `/var/lib` only root writes beside it.

A machine whose `/var/lib` is mounted after its system activates at a
boot has its moment from the unit, which runs after the machine's
local file systems are mounted; one mounted later, over a network
say, is not one the unit waits for. One whose `/var/lib` is emptied
at each boot says the last boot: such a machine wants the folder
mounted from a disk that stays.

[machines]: ../../docs/machines.md
