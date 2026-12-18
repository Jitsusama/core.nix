# Machines

Machines live in the machine repositories that build on core.nix, never in
core.nix itself. This is how one is defined, changed and applied.
[`examples/`][1] has a whole machine of each kind, evaluated by
`nix flake check`, `cloud-node.nix`, the least machine a cloud provider
makes for a realm, and `in-a-realm.nix`, what a machine adds so agents work
on it: its realm, the pi its sessions start as and the agents daemon. A VM
test boots that one from core's outputs alone.

## Defining One

A machine is a call to the stock builder in its repository's `flake.nix`,
with the roles it plays, the repository's own modules and a directory of the
machine's own settings:

```nix
nixosConfigurations.laptop = nixpkgs.lib.nixosSystem {
  modules = [
    core.nixosModules.workstation
    core.nixosModules.graphical
    self.nixosModules.personal
    ./machines/laptop
  ];
};
```

Each system role brings home-manager in and gives every account its
home-manager half, so the account needs no imports of its own. A machine
whose model core.nix knows also imports that hardware, such as
`core.nixosModules.dell-xps-14-da14260`; [the hardware guide][2] says what
each brings. A Mac is the same with `nix-darwin.lib.darwinSystem` and
`core.darwinModules`.

## The Repository's Own Modules

A machine repository's own modules are what it adds to every machine of its
own, such as an identity or the apps no role brings. They're imported beside
core's roles, named for the machines they're for (`personal` here), and they
set core's options rather than repeating what core does, importing the core
module that declares each option they set:

```nix
# personal/home.nix, given core by the repository's flake.nix
{ core }:
{
  imports = [ core.homeModules.identity ];
  jitsusama.identity.email = "joel@example.com";
}
```

It checks each module alone, as core checks its own, so one that quietly
needs another fails in its checks rather than on a machine.
`core.lib.bareNixosModule` and `core.lib.bareDarwinModule` are the least
machine of each class, with one account, `someone`, for the check to add the
module to. They are for checks only, never a machine's base: they allow
the unfree packages core names and nobody logs in to the account. Their platform and state
versions are weaker than a checked module's own default, and so are the
NixOS one's boot loader and disk and the Mac one's primary user.
`core.lib.evaluates` is a check that a machine evaluates and no module
warns. The module is given `core` through `importApply`, as core gives its
own, so an error names its file:

```nix
home-on-nixos-personal = core.lib.evaluates pkgs "home-on-nixos-personal" (
  nixpkgs.lib.nixosSystem {
    modules = [
      core.lib.bareNixosModule
      {
        home-manager.users.someone.imports = [
          (nixpkgs.lib.modules.importApply ./personal/home.nix { inherit core; })
        ];
      }
    ];
  }
);
```

A machine repository holds only what is its owner's: a module any machine
could use belongs in core.nix, where every machine takes it. So each of its
modules says in its opening what of its owner's it holds, and a check holds
them to it, given what the owner's things are called, since core names
nothing that builds on it:

```nix
every-module-says-whose-it-is = core.lib.everyModuleSaysWhoseItIs pkgs {
  src = ./.;
  # The owner, as a failure says it, and what its things are called.
  whose = "Example";
  names = [
    "Example"
    "\\bForge\\b"
  ];
  # Each module that waits, with the points it waits on.
  waiting = (core.lib.waitingLists pkgs).points ./every-module-says-whose-it-is-waiting;
};
```

A module is each folder of `modules/`, or of the folders `under` names. Its
opening is the comment its `home.nix`, `nixos.nix`, `darwin.nix`,
`system.nix` or `package.nix` begins with, its `SKILL.md`'s front matter or
its `README.md`'s title and first paragraph; `openings` names others. One
whose opening names nothing of its owner's fails, told it belongs in
core.nix, unless it waits on `says`; a module a reader found to hold what any
machine could use, whatever its opening names, waits on `holds` until it has
moved or been split. One waiting on `says` that says, or waiting and gone,
fails too, so the list only shrinks.

It reads core by its outputs, as [architecture.md][8] asks, through another:

```nix
core-is-read-by-its-outputs = core.lib.coreIsReadByItsOutputs pkgs {
  src = ./.;
  # What the flake calls core, each name it takes it by.
  inputs = [ "core" ];
  # How many lines reading inside core each file holds while core gives an
  # output for what each reads.
  waiting = (core.lib.waitingLists pkgs).counts ./core-is-read-by-its-outputs-waiting;
};
```

A line of Nix that follows the input with a path, as
`"${core}/modules/calls/package.nix"` does, breaks when core moves the file.
A file holding more such lines than it waits with fails, told to ask core
for an output, and one holding fewer fails until its count is lowered. The
rule sees a path that follows the input's own name, so `inputs` lists every
name the repository takes core by, and a path built through another name is
unseen.

Fourteen things such lines have read are outputs already:

```nix
# The command that exits 0 while a call is on, 1 while none is and 69 when
# it can't tell; given --here it asks about this machine alone. Work held
# only on 0, as core's daily read of its code is, runs when it can't tell;
# work that must never run beside a call runs on 1 alone.
aCallIsOn = lib.getExe (core.lib.aCallIsOn pkgs);
# git's own clean-up for the repositories under the roots it is given, for
# a unit of the machine's own where the night's job (homeModules.git-upkeep)
# doesn't fit. Only the command comes with it, and what follows this list
# says what its unit must then give it.
gitUpkeep = lib.getExe (core.lib.gitUpkeep pkgs);
# The terminal kit's crate alone, which a Rust package lays beside its own
# crate (commands.md says how its Cargo.toml names it).
kit = core.lib.terminalKit;
# A VM test whose tests are a file of pytest tests, run by the host with the
# package set given. Core hands its own a set whose virtiofsd and tester
# are wrapped (checks.nix says why); a plain set runs with nixpkgs' own.
boots = core.lib.pytestVmTest pkgs {
  name = "boots";
  tests = ./boots-vm-test.py;
  nodes.machine = { };
};
# The text `pi-carry brings` is worded in, at the core this lock holds,
# which is the harness that core's own modules install: `says` words each
# line, `ends` names each end and `folder` reads the folder asked of. A
# check holds each line and end its unit believes to this text, so core
# wording one anew fails that check when the lock moves. Read as
# `core.lib.carryBrings or null`, a lock from before it reads as null:
# build the unit to believe nothing then, never as if every word held.
# It speaks for the harness this lock lays, and a session a pi runs is
# carried by the harness that pi loaded. So what a session's own carry
# leaves where it lies is its presence's `carryLeaves`, a list: `leaves`
# names each word in it and `presence` the field. A unit reads it of a
# session its own machine's node lists as running, and believes two
# words, `older-files`, a file never added older than the session, and
# `credential-files`, one made since that reads as holding a credential
# or that nothing read (a file past 8 MiB, what would take the read past
# 64 MiB in all, an archive or a database, or every such file where
# gitleaks isn't in the system's own profile), each left where it lies,
# as is one made after the carry's read, and only of a
# checkout `says` has go as a tree of that session's own. A unit that
# lets a session leave such a checkout wants both words of it. No
# list, a list without a word, a session parked or ended, or a
# checkout `says` has go by the work tool's record, reads as a carry
# that takes every file never added.
brings = core.lib.carryBrings;
# The shell's source, for a piece of the machine's own linted beside it as
# an account's shell lays them out: its folder whole, and by name the
# daemon, the sessions list, the piece every piece builds on, the keys a
# query binds, the script that writes the folder's module list, the people
# source and the compositor's binds.
shell = core.lib.shellSource;
# The shell's key clock, which its daemon imports, for that lint's path:
# built on Linux alone, on this pkgs' Qt, and not the one the shell loads.
keyTimesQml = "${core.lib.keyTimes pkgs}/lib/qt-6/qml";
# qmllint printing every message it counts toward its exit.
qmllint = lib.getExe (core.lib.qmllintCounted pkgs);
# spend-watch, whose `contract check FILE` holds a feed of the machine's
# own to the contract every feed's lines keep. It builds on Linux alone.
spendWatch = lib.getExe (core.lib.spendWatch pkgs);
# The program that empties a machine of its sessions, for a unit of the
# machine's own. It asks the `mycelium` on the path of what runs it and
# brings none, and builds on Linux alone.
empties = lib.getExe (core.lib.emptiesAMachine pkgs);
# The file core's held counts are kept in, by its path from core's top, for
# a reader told a checkout of core: `core.lib.heldCounts` is what it held
# at the core this lock holds.
heldIn = core.lib.heldCountsLieIn;
# Three files of core's read for their text: the script the Linux builder's
# room job runs, the measure that files a stale list of machines, and the
# shaper's lanes. Each holds the line core's own check finds in it.
roomScript = builtins.readFile core.lib.builderRoomWrittenIn;
staleList = builtins.readFile core.lib.staleListMeasureWrittenIn;
lanes = builtins.readFile core.lib.shaperLanesWrittenIn;
```

A repository's dev shell takes one more, `core.lib.cargoForAgents pkgs`, put
ahead of cargo in its packages: an agent's cargo there goes through
`nix-offload cargo` as it does in core's shell, so a machine that sends its
builds away is heard in that repository too, and a person's cargo is as it
was. It stands ahead of that package set's cargo; a shell whose cargo is
another's names it with `.override { cargo = ...; }`.

A unit that runs `gitUpkeep` gives it what `homeModules.git-upkeep` gave its
own, since the command holds none of it:

- The account that owns the repositories, never root: git runs as the unit does.
- `--keep` only for a root where no fenced command can write a clone's config,
  which git reads and may be told to run a program by; every other root goes to
  `--name`, which counts and names and runs git nowhere. Core's
  `modules/git-upkeep/README.md` says which roots those are on a machine core fences.
- Every `--keep` root before any `--name` root, and no `--name` root inside a kept
  one: a repository belongs to the first root whose listing reaches it.
- Its ends read as the module's unit reads them: 75 is a rest or a bar and no
  failure, and a run stopped at its time ends by the signal that stopped it,
  having said so in its line.
- A bound on its time, and a limit on its memory: the command stops git by its own
  cgroup's memory pressure, which shows only where the unit is held to a limit, as
  the module's is to 2 GiB.
- What it must not run beside, as a call: the module asks before it starts the
  command.

Each list is a folder of a file an entry, as core keeps its own
(`tests/rules/README.md`), and code-health counts both for a repository it
reads each day, wherever the folders lie: `modules-for-core`, the modules
that wait, `module-lines-for-core`, the lines in them, and
`paths-into-core`, the lines reading inside core. It finds a list by its
folder's name alone, `every-module-says-whose-it-is-waiting` and
`core-is-read-by-its-outputs-waiting`, and reads each entry as
`{ "name" = held; }` written out: a list kept under another name, or given
to its rule as a set written in place, passes the rule and has no figure,
and an entry written another way is counted as one and said unread. Nothing
judges a figure until the machine gives it a target among code-health's
`targets` for that repository: set each to the day's count, and lower it in
the change that takes an entry off its list.

An entry's file is named for its path, each "/" as "+", so a path holding a
"+" or an "@" can't wait: rename it, or mend it in the change that meets
the rule. What counts as a path into core is core's to say, at the commit
the repository locks, so a move of that lock may raise or lower a file's
count with no line of the repository changed; whoever moves the lock moves
the list with it.

## The Machine's Own Directory

It holds what belongs to that machine alone:

```nix
# machines/laptop/default.nix
{
  imports = [ ./disks.nix ];

  networking.hostName = "laptop";
  nixpkgs.hostPlatform = "x86_64-linux";
  users.users.jitsusama.isNormalUser = true;
  system.stateVersion = "25.05";
  home-manager.users.jitsusama.home.stateVersion = "25.05";
}
```

Keep it short. Anything another machine could use becomes a module instead,
and a `README.md` beside it records the hardware, where things live, and what
to check after installing.

## Changing What core Sets

A machine or its repository's own modules change what core sets with the
module system alone, in this order of preference:

| To                                    | Write                                         |
| ------------------------------------- | --------------------------------------------- |
| Add something                         | Just set it; lists and attribute sets merge   |
| Change a setting core expects to vary | Set its `jitsusama.*` option                  |
| Change any other value core set       | `lib.mkForce` on that one value               |
| Remove a module a role brought in     | `disabledModules = [ core.homeModules.bat ];` |
| Go without a role                     | Don't import it; import the modules you want  |

When more than one machine has to `lib.mkForce` the same value, core gets an
option for it instead.

A configuration file core writes as text, such as niri's `config.kdl`, merges
as lines, so a machine adds its own after core's with `lib.mkAfter`. A
screen's settings are the exception: niri reads only the first `output` block
that names a screen, so a machine sets them in `jitsusama.niri.outputs`, where
they join core's in one block, and a second block for a screen is refused:

```nix
home-manager.users.jitsusama.jitsusama.niri.outputs."eDP-1" = [
  "scale 2"
  "position x=560 y=1440"
];
```

A laptop's account names the timed units that rest while it's on battery,
since a battery is the person's, each by the service its timer starts:

```nix
home-manager.users.jitsusama.jitsusama.rests-on-battery.units = {
  repos-count = { };
  night-shift-repack = {
    longestHours = 72;
    ran = "%S/night-shift/repack.done";
  };
};
```

A run due off the charger is skipped and never made up, and the timer keeps
its beat. A unit naming `longestHours` runs anyway once it has rested that
long, on a battery over half, or over the `overCharge` it names, which is 0
for a light unit other work depends on. The condition is the service's, so a start by
hand is skipped too: a unit something starts and waits on isn't named. The
option's own words in `modules/rests-on-battery/home.nix` say the rest.

An unfree package is allowed only by name, so a machine that installs one of
its own names it in its system configuration, even when its home
configuration installs it, since home-manager uses the system's nixpkgs. The
name is the one `lib.getName` gives, the package's `pname`, and the lists
from every module join:

```nix
nixpkgs.config.allowUnfreePackages = [ "google-chrome" ];
```

## Applying It

```sh
nix flake check --keep-going
nixos-rebuild build --flake .#laptop
nix store diff-closures /run/current-system ./result
sudo nixos-rebuild switch --flake .#laptop
```

On a Mac, `darwin-rebuild` takes the same arguments, with `sudo` only for the
switch. home-manager is part of the system, so one switch applies the
machine and the account together.

On a NixOS workstation, an account in `wheel` can switch to a system it built
without a password: `switch-system ./result` after `nixos-rebuild build`.

A machine that imports `update-to-main` updates itself instead, with nobody
at it: one of its `jitsusama.update-to-main.askers` runs
`update-to-main ask`, and root fetches the repository's main, builds the
system only if a key in `signers` signed it and it descends from what the
machine runs, switches, and goes back if the machine isn't whole after. The
ask names no system, so whoever asks can't choose what runs. How the
last update ended is kept as its line, for the askers to read, in
`/run/update-to-main/last.json` on NixOS and
`/var/run/update-to-main.last.json` on a Mac, so it's there though the
switch restarted whoever asked. While one runs, its latest line is in
`running.json` beside it on NixOS and `/var/run/update-to-main.running.json`
on a Mac, gone once it ends. An asker can end one still fetching or
building with `update-to-main stop`, one a hold was given for too, whose
hold is then spent; a switch under way runs on. The
follower asks for a switch at most every 30 minutes while someone is at the
machine, since each restarts the desktop's shell, and every 10 once nobody
has touched it for 10 minutes. A system built elsewhere is had meanwhile, by
its command, so the ask that ends the wait finds it in the store, or built
elsewhere where the command holds the copy back for the ask. It stops
one itself once it has fetched for 30 minutes heads main has since moved
past, so the next ask fetches the new ones; a build it lets finish and
switch, however far main moves, and follows main after:

```nix
jitsusama.update-to-main = {
  repository = "https://github.com/someone/machines";
  output = "nixosConfigurations.laptop.config.system.build.toplevel";
  signers.openpgp = [ ./forge-merges.asc ];
  askers = [ "someone" ];
  health = [ ];
};
```

Nobody being at it, an update mustn't cut what the machine is busy with.
Each of `refuseWhile`'s commands is asked before an update starts and
again before it switches, and while one succeeds the ask is refused; a
command that can't tell counts as busy. What was built stays, so the next
ask switches at once. On NixOS a call is always one, as `modules/calls`
counts it in any account's PipeWire; a machine adds its own:

```nix
jitsusama.update-to-main.refuseWhile = [
  {
    command = [ "/run/current-system/sw/bin/backup-running" ];
    why = "a backup is running";
  }
];
```

One with `refusesTheAskAlone` is asked only as the follower's ask comes,
before anything is fetched, never before the switch, since by then a load
it reads is the build's own; a person's own ask builds anyway. The
follower asks again soon after such a refusal only when the heads it
looked at aren't the ones the machine runs. With
`refusesAtMost` it refuses that many seconds of asks at most, then lets
one through, so a command that can never tell doesn't refuse the update
that would mend it. A Mac refuses this way while
`modules/update-to-main/mac-room.sh` says it's short of memory, for two
hours at most: it has room only from two readings a minute or more apart,
both at 35% free or over, with nothing swapped out between. Its load isn't
read, since a load counts work nothing can move.

A refusal ends with the command's last line on standard error only with
`saysWhy`, as mac-room.sh's readings do, since a line said beside, as
the call check's caution that a peer went unheard, is no reason it's
busy. A machine's own command that explains itself there sets it; what
one that can't tell says is kept either way.

On NixOS a switch the follower asked for waits, once built, while someone
is at the machine, for 45 minutes at most, since a switch may restart what
they're typing into. Someone is there from a key or touch until the
shell's lock takes the screens, five minutes on, not only for the two
minutes swayidle's mark stays up, since someone reading with their hands
off is still there. With `switchesWhileHere`, it reads what the switch
would stop or restart first: the system's half by the new system's own
`switch-to-configuration dry-activate`, each account's by sd-switch's dry
run between its home-manager generations. It waits only while that names
a unit in `spares`, by a glob of its name, or in `sparesSlices`, or one of
`waitsWhile`'s commands says so. A unit the dry run keeps that then takes
its new files by its own hand-over, as the shell does once the launcher is
idle, is named in `handsOver` and read as restarted; the shell's is named
by default. A list it can't read whole waits, as one
naming them would: a tool that fails or runs out of time, words from
either tool it doesn't know, an account it can't find. A list is kept a
minute and read again after, since what a switch restarts depends on what
runs, and the journal says each list it read and the rule it went by once.
The read runs the new system's dry activation as root before the switch,
so a pause asked during the wait is seen only after it:

```nix
jitsusama.update-to-main.switchesWhileHere = {
  enable = true;
  spares = [ "niri.service" "pipewire*" "NetworkManager*" ];
  sparesSlices = [ "app.slice" ];
};
```

A screen something keeps awake never locks, so a switch naming a unit it
spares waited its whole 45 minutes while the person slept. With `away`,
such a switch goes once the account of each unlocked session on the
screens has a mark in its runtime folder saying `says`, written at least
`seconds` ago, and no swayidle mark beside it. The shell's
`quickshell-away` says `away` ten minutes after the last key or pointer,
a screen kept awake or not, so `seconds = 600` goes twenty minutes after
it; a call or a video standing by then holds it at `here`, and one that
comes once it says `away` doesn't turn it back, which only a key does. A
mark missing, a link, saying
another word or newer waits. `waitsAtMost` raises the 45 minutes, and
past the hour the whole wait runs as long, since such a switch no longer
needs the cap to go overnight.
The journal's line saying a switch went opens with what let it: nobody
there, the person away, or none it spares:

```nix
jitsusama.update-to-main.switchesWhileHere = {
  away = { mark = "quickshell-away"; says = "away"; seconds = 600; };
  waitsAtMost = 3 * 60 * 60;
};
```

A repository whose host signs nothing is followed by what the host names
instead. With `hosted` set, root asks the host for main over TLS with a
token the account's `token` command prints, reads that commit's objects from
the account's checkout, which git checks against it, and builds the flake in
`directory`. The account fetches main into its checkout when the commit
isn't there yet, into `refs/update-to-main/main` rather than a branch, and
fetches each of `inputs`, the private ones, by its lock. In a repository
whose main moves more often than the folder does, `changed` names a
command that prints the newest commit on main changing `directory`; while
that commit's folder is the one last built, nothing is fetched or built.
The fetch keeps a reflog for its ref, runs none of git's upkeep in the
checkout and moves no submodule, and its log says when it ran, how long it
took, where main moved and how much the objects grew.
The account's answer only ever spares a fetch, since what's built is
still a commit the host named. The machine then trusts the host and takes
no signers:

```nix
jitsusama.update-to-main = {
  repository = "https://forge.example/someone/everything.git";
  output = "nixosConfigurations.laptop.config.system.build.toplevel";
  hosted = {
    user = "someone";
    checkout = "/home/someone/everything";
    directory = "machines";
    token = [ "/home/someone/bin/forge-token" ];
    changed = [ "/home/someone/bin/forge-last-change" "machines" ];
    inputs = [ "private-modules" ];
  };
  askers = [ "someone" ];
  health = [ ];
};
```

An input the machine should run at its own main, rather than wait for the
flake's lock to move, is named in `follows` with its repository and
signers. Root fetches that main, checks its signature and that it descends
from the lock's commit and from what it last followed, and builds with the
input overridden to it; an ask with main where it was builds again when a
followed main moved. `update-to-main ask --at core=COMMIT` builds with that
input at COMMIT, by its full id, instead of its main's head, so a machine
can step back from a merge held until its mend lands and still take
everything before it. The commit must be on that main, signed, and past
what the machine last followed, so the ask only ever chooses how far
forward to go, and holds judge it as they judge a head. `--at
self=COMMIT` pins the flake's own repository the same way: the machine
builds main at COMMIT, once main's head is shown to hold it, rather than
at a head that moved since, so a switch can build exactly what a build
made ahead of it was made from. `--at system=PATH` beside `--at
self=COMMIT` switches to a system built elsewhere, evaluating and
building nothing here, for a machine whose person would feel its own
build; it reads main as an ask pinned to COMMIT does, which on a hosted
main with no API may fetch it into the checkout. PATH must be in the
store, a system the machine's kind switches to, not content-addressed,
and signed by one of the public keys the
module's `trustedBuilders` names, as Nix verifies; none are named by
default. Only PATH itself is verified against those keys; what it
refers to is trusted as the store trusts it. That PATH is main's build
is the key holder's word, so a key is named only when it is made for
this door and this one machine, never a builder daemon's, which signs
whatever it builds, nor one the machine takes paths by. A signature
doesn't age, so PATH must also say, in its own files, that it's this
machine's and what it was built from: `etc/hostname` naming what the
running system names, which must name one, so the door is shut on a
machine whose system sets no host name, as a Mac's doesn't; `built-from`
holding main's commit as 40 lowercase hex with no newline; and
`built-with`, a JSON object holding each followed input's commit by its
name, which a machine that follows no input may leave out. A machine's
configuration writes both with `system.systemBuilderCommands`, only where
its builder gives the commits, never in its own builds: a system that
holds a commit is a new store path at each one. The commits are judged
as an ask naming them is: main's must be COMMIT and on main, and each
must be signed where its main is trusted by signature and descend from
what the machine last ran, one of them past it, so an older system the
key signed, a branch's, one built with an older input, or another
machine's, is refused; once switched, they're what the next update
judges from. A hold on any commit, a holds file that doesn't read or a
held change refuses the ask before main is read, no input may be named
beside `self`, and a system whose boot is checked is built here. PATH is
rooted only once nothing refuses it, so the asker keeps its own root
until the ask answers. A key is taken out by dropping it from the option
and switching. With `builtElsewhere` set, the follower asks this way by
itself: at heads it would ask at, it runs that command as its account
with each head as NAME=COMMIT, main as `self`, and asks for the system
the command brought into the store and named, at the commits its
`built-from` and `built-with` say. One built behind the heads is asked
for at its own, and the heads looked at are asked at again once the
spacing after its switch ends; one the machine already runs isn't asked
for, and one whose ask failed or was refused waits by its path as one at
the heads waits at them. Files that don't name whole commits are asked
at the heads looked at, for the daemon to refuse. While the command
names none, or fails, it asks nothing at those heads, so nothing is
built here, and says why once. While the spacing after a switch holds
the ask it runs the command ahead, with `UPDATE_TO_MAIN_LOOK=ahead` in
its environment, and `ask` at the ask: ahead, once the command has the
system built and signed elsewhere, it may print `held` rather than its
path, bringing it in only at the ask, which counts the heads as had
ahead, says so once and runs the command no more at them until the ask.
Printing nothing still says none is built yet, and the command is run
again at the next look. Only `ahead` may hold a copy back; none, or any
other word, is the ask. A command that prints a system behind
the heads wants a follower that asks for it this way: an older one is
refused each time, so the command prints one only once the machine runs
this follower, and stops before going back past it. Where the daemon has refused
every system built elsewhere for the system or the ask itself (its key,
its machine, its commits) for an hour since an update last went through,
across new heads and any busy ask between, the person is told once, since
no call or pause ending lifts that; a refusal for being busy or a hold
never is, nor one of a system no newer than what runs. A system from a
commit older than what runs, with each input at what runs, is no newer
while main still holds what runs, as one built at a hosted main's last
change to the flake's folder is once a person's update took main's head
past it; the folder's next change lifts that. An update a person asks for
that goes through starts the hour again, and leaves a pause already told
as told. A pause is told once it's a day old and the machine hasn't
switched for a day, whoever asked for the switch, so a machine an asker
updates under a pause is told nothing of it; a switch stands in for
keeping up, though one can be made without reaching main. The follower
reads the last switch from the system profile, since a switch starts it
again before it may have told anything; an ask that ends unchanged
switches nothing and doesn't count, and a rollback or a failed switch's
way back does. The pause told is kept beside what the machine runs, in
`follower-told.json`, once a command gave its notice, so a follower
started again doesn't tell it again inside the week it was told in, an
unreadable held file's among them; where the account has no home to
keep it in, each start tells it again. A notice is to name no command,
no file to make and no way to ask, since a desktop has nowhere to do
them: a daemon's why is given up to where it turns to what its asker
does next or to a line of Nix's, without any command it names, and the
follower's log keeps each why whole.
An input of an
input is named by its path, `follows."core/mycelium"`, and `--at` may be
given once for each input. One with `asked = true` never follows its own
main: it moves when an ask names it, or as its lock moves, so a merge to a
followed parent that bumps its pin still moves it, as before. Once asked,
it stays at that commit while it is ahead of its pin, and lets go once the
lock pins it, past it or off its line, or no longer has it. Its pin is the
lock of the nearest input above it that is followed, at the commit built,
or main's where none is. An ask joins an
update running only when both were asked at the same commits, and is
refused otherwise. With `elsewhere = true`, the machine builds only the
pieces nixpkgs marks light itself and sends every other to `builders`,
the Nix daemon's when it names none, failing rather than build one when
none takes it. A builder takes only pieces asking for what it must have,
as one kept for big builds does, so with `here` set what the builders
don't build is built here instead, a few cores at a time and only while
CPU pressure over the last minute is below `here.busyAt`, 15% unless set;
a Mac keeps no pressure, so there they always wait. A big build, one
asking for `big-parallel` as the kernel does, never builds here: it goes to
the builders before anything builds here, and while none takes it the
machine stays as it is. The pieces built from none of the big ones go to
the builders beside them, and those built from one after. A build that
says nothing for four minutes, its pieces' logs included, is taken for
one waiting on a builder that doesn't answer: it's stopped, and what it
held goes here or fails saying why. Once a piece has begun to build, or
to copy back from a builder, it may say nothing for twelve, since a
compile can work quietly for minutes. Past its limit it's stopped only
if its pieces did no work either, read as CPU time and bytes written
from their cgroups here and from each builder's `health.json`, and
never after an hour of quiet.

A small NixOS machine can set `batches = { };`. Once
its system needs more than `batches.pieces` built, 100 unless set, they
build a batch at a time, the pieces built from none of the others first.
The Nix daemon's worker serving one build grows with what it's given, so
one big build can run the machine out of memory where its batches don't.
Each batch, and the system's own build after them, starts only once Linux
says the memory available and the swap free come to `batches.roomMiB`
together, 6 GiB unless set. An update that waits `batches.within` seconds
for that, half an hour unless set, fails and leaves the machine as it is.
Building `elsewhere`, what isn't light goes to the builders in batches
too, since the worker grows wherever the pieces build, with no wait for
room, and the light pieces left build here in batches after.

A switch that would restart what a hold covers is built, then waits. The
ask that brings the hold's grant switches to what was built, though main
has moved on since, and no stop ends it; the next ask takes the newer
head. No ask starts or switches while the machine is shutting down.

Code that may go to some builders and not others is named in `kept`, by
patterns over its pieces' names. Those pieces go only to `kept.builders`,
and when it names none an update needing one fails. A piece built from a
kept one, such as a wrapper, a unit or the system itself, would carry it
to whichever builder took it, so it's built here, where the kept one now
is, with no builders at all, as kept pieces their own builders don't
build are when `here` is set:

```nix
jitsusama.update-to-main = {
  follows.core = {
    repository = "https://github.com/someone/core";
    signers.openpgp = [ ./forge-merges.asc ];
  };
  elsewhere = true;
  here.busyAt = 15;
  kept = {
    names = [ "secret-tool" "secret-service*" ];
    builders = "@/run/kept-builders";
  };
};
```

## Formatting and Linting

A machine repository formats and lints its code as core does by giving
treefmt-nix core's linters beside its own `treefmt.nix`, which adds only what
it alone has:

```nix
# flake.nix
treefmt =
  pkgs:
  treefmt-nix.lib.evalModule pkgs {
    imports = [
      core.treefmtModules.treefmt
      ./treefmt.nix
    ];
  };
```

Each linter reads core's own settings, so `nix fmt` there holds code to
exactly what it holds core's to. Lua is read as the program that runs it does,
which the repository says in a `.luacheckrc` of its own. Every `.js` file is
read as JavaScript QML imports; one a browser runs instead goes in the
repository's `settings.formatter.qt-javascript-lint.excludes`. A VM test's script,
kept in a `*-vm-test.py` file, imports the test driver's names from
`driver_names` under `if TYPE_CHECKING:`, as [testing.md][3] says, and
mypy reads them and the driver's own types from core.

Its Rust meets the same clippy lints as core's crates, through a check it
names in its own checks:

```nix
my-tool-passes-clippy = (core.lib.clippy pkgs).passes {
  name = "my-tool-passes-clippy";
  package = pkgs.callPackage ./modules/my-tool/package.nix { };
};
```

clippy reads core's `clippy.toml` unless `settings` names a folder holding
the repository's own, for names of things its docs use that core's don't.

Its docs name only what exists, as core's do, through one more:

```nix
docs-name-what-exists = core.lib.docsNameWhatExists pkgs {
  src = ./.;
  # Each mention of something deliberately absent, as `file path`, with why.
  exempt = [ ];
};
```

It fails on a relative link that resolves to nothing, and on a backticked
path starting with one of the repository's own top folders that names
nothing, read from the root, the doc's folder, or the top of a crate or a Node
package the doc lies in, the folder that holds its `package.json`. A link to
an address or a mailbox is passed by.
What follows a `#` in such a path is a place on a page and isn't looked
for, though an exemption names the path as the doc writes it, so one whose path
is there without it is stale. Code blocks aren't read. Given `descriptions`,
the folder below as a name from the repository's top rather than a path, each
backtick-quoted path one of its files names is held too, and exempted as
`check-descriptions/<check>.nix path`. A path written bare there is read by
nothing.

It says what each of its checks proves as core does, a file for each in a
folder, through two more:

```nix
every-check-is-described = core.lib.everyCheckIsDescribed pkgs {
  folder = ./check-descriptions;
  # Every check's name, and those among them said somewhere else.
  named = lib.attrNames checks;
  saidElsewhere = [ ];
  # Whether a sentence is written a clause a line.
  clauseALine = true;
};
descriptions = (core.lib.checkDescriptions pkgs { folder = ./check-descriptions; }).descriptions;
```

A description is `check-descriptions/<check>.nix`, one indented string as
nixfmt lays it: a line of two single quotes, the sentence's lines each two
blanks in, and a line of two single quotes. It is read as text, so a slip is
named by its file and line rather than stopping every check, and
`descriptions` gives each file's sentence by its check's name, its lines
joined by a blank each, for a check's `meta.description`, and `null` for a
file holding none, which the check names. The check takes no call without
`named`, and fails on a check with no file, but those `saidElsewhere` names;
a file naming no check, and a name `saidElsewhere` holds that is no check's,
unless `everyCheckIsNamed = false;` says the names given aren't every check,
as on a system that builds only some; anything in the folder but its
`README.md` that isn't a description; a line that would read otherwise as
Nix; and the descriptions as one file back beside the folder. With
`clauseALine` a line ends after every comma, semicolon, colon and full stop
a blank follows outside a code span, and nowhere else, so two changes to one
description conflict only in the same clause or the one beside it. Where the
descriptions were rows of a Markdown table that lives on for the checks said
elsewhere, `table = { file = ./README.md; heading = "Checks"; rows = [ ... ];
}` holds the first table under each `##` heading with those words in it to
the rows named, each by its first cell, so a row a rebase brings back fails
rather than being read by nothing.

Its code comments are held the same way, through another:

```nix
comments-name-what-exists = core.lib.commentsNameWhatExists pkgs {
  src = ./.;
  # Each mention of a path gone, as `file path`, once for each, until fixed.
  waiting = [ ];
};
```

It fails on a comment naming a path from one of the repository's top folders
that names nothing while the folder under the top it names still stands, and
on a waiting line listed more often than it's found, so the list only shrinks.
It reads whole-line comments in the languages code-health's stale.rs knows:
`//` lines in Rust, JavaScript, TypeScript, QML and C, `#` lines in Nix,
shell, Python, TOML and YAML, block comments opening a line in Nix and the
five that use `//`, and Python's docstrings, plain or with up to two of the
r, b, f and u prefixes, where a statement starts (a module's top, or past
a line ending with a colon); not markdown.

Every folder says what it holds, as core's do, through another:

```nix
every-folder-says-what-it-holds = core.lib.everyFolderSaysWhatItHolds pkgs {
  src = ./.;
  # Each folder still waiting for its note, with why.
  waiting = [ ];
};
```

A folder says what it holds with a README.md or AGENTS.md, an entry file
such as `home.nix` or `Cargo.toml` whose first line is a comment, or a line
of its parent's README opening with its name. A top folder may instead have
a line in the README's map, its name and then a comment, as
`machines/   # one folder per machine`. A waiting folder that has its note,
or is gone, fails too, so the list only shrinks.

Its long files and crowded folders say why, as core's do, through another:

```nix
every-long-file-says-why = core.lib.everyLongFileSaysWhy pkgs {
  src = ./.;
  # Each file or folder past its limit that waits to be split.
  waiting = [ ];
};
```

A code file past 800 lines says why it stays whole in its opening comment,
in a sentence beginning "Long because", and a folder of more than 40
entries in its README.md or AGENTS.md, in one beginning "Many entries
because", as [conventions.md][5] says. A waiting one that's
split, says why or is gone fails too.

Its programs live in files of their own language, as core's do, through a
third:

```nix
programs-live-in-their-own-files = core.lib.programsLiveInTheirOwnFiles pkgs {
  src = ./.;
  # How many programs in strings each file holds while they move out.
  waiting = { };
};
```

A Nix string of more than five lines that runs as shell, or opens as QML,
Python or JavaScript, moves into a file of its language, unless it's a
short splice of values or says why it's kept, as [conventions.md][6] says.

Its tests wait on events, as core's do, through a fourth:

```nix
every-fixed-wait-says-why = core.lib.everyFixedWaitSaysWhy pkgs {
  src = ./.;
  # How many sleeps without a reason each test file holds while they go.
  waiting = { };
};
```

A sleep in a test polls inside a loop, or says what passes while it waits,
in a comment on its line or just above or by a named constant, as
[testing.md][3] says.

Its failing assertions say what was wrong, as core's do, through a fifth:

```nix
every-assert-says-what-was-wrong = core.lib.everyAssertSaysWhatWasWrong pkgs {
  src = ./.;
  # How many assertions without a message each file holds while they gain one.
  waiting = { };
};
```

A Rust `assert!` or a Python `assert` of anything but a comparison carries a
message saying what was expected.

Its tests run or fail, as core's do, through a sixth:

```nix
every-test-runs-or-fails = core.lib.everyTestRunsOrFails pkgs {
  src = ./.;
  # How many skips each test file holds while its tests come to run.
  waiting = { };
};
```

Its lint suppressions say why, as core's do, through a seventh:

```nix
every-suppression-says-why = core.lib.everySuppressionSaysWhy pkgs {
  src = ./.;
  # How many suppressions without a reason each file holds while they gain one.
  waiting = { };
};
```

Its shell scripts meet shellcheck's optional checks that find faults, as
core's do, through an eighth:

```nix
every-script-meets-shellcheck-at-its-strictest =
  core.lib.everyScriptMeetsShellcheckAtItsStrictest pkgs
    {
      src = ./.;
      # How many findings each script holds while they're fixed.
      waiting = { };
    };
```

Its test code keeps each function once, as core's does, through a ninth:

```nix
every-test-function-lives-once = core.lib.everyTestFunctionLivesOnce pkgs {
  src = ./.;
  # How many copied functions each test file holds while they move.
  waiting = { };
};
```

Its Cargo.lock files name what its crates' manifests take, as core's do,
through a tenth:

```nix
every-lock-agrees-with-its-manifests = core.lib.everyLockAgreesWithItsManifests pkgs {
  src = ./.;
  # The locks, by path, that disagree while each is refreshed.
  waiting = [ ];
};
```

Each folder's scripts find what they import when one changes alone, as
core's do, through an eleventh, given only its Python, so an edit to
anything else doesn't run it again, and its treefmt's settings, for the
mypy it runs and the files it hands it. Core runs it on Linux alone, as
its formatting check, since mypy reads that system's Python. Its Python is
every `.py` and `.pyi` file, those mypy is handed and those it reads for
what they import; a repository that hands mypy other names keeps them here
too, or they go unjudged:

```nix
every-script-finds-what-it-imports = core.lib.everyScriptFindsWhatItImports pkgs {
  src = pkgs.lib.fileset.toSource {
    root = ./.;
    fileset = pkgs.lib.fileset.fileFilter (file: file.hasExt "py" || file.hasExt "pyi") ./.;
  };
  inherit ((treefmt pkgs).config.settings) excludes;
  inherit ((treefmt pkgs).config.settings.formatter) mypy;
};
```

Its Rust says when a file read fails rather than reading nothing, as core's
does, through a twelfth:

```nix
every-failed-read-says-why = core.lib.everyFailedReadSaysWhy pkgs {
  src = ./.;
  # How many reads that take a failure as nothing each file holds while they go.
  waiting = { };
};
```

A `fs::read_to_string` or `fs::read` outside its tests whose failure its
expression takes as nothing says why in a comment on its statement, or on
a line of its own just above it, as [conventions.md][7] says. When core
learns a shape the rule missed, a lock bump can find reads a repository
never touched: the failure names each one, and their counts per file are
the waiting list to give it. When core stops taking a shape it read
wrongly, a bump can find fewer instead, and the failure names each count
to lower.

Its shell reads a file as it is after a reload, as core's does, through a
thirteenth:

```nix
every-read-after-a-reload-waits-for-it = core.lib.everyReadAfterAReloadWaitsForIt pkgs {
  src = ./.;
  # How many reads from before a reload each file holds while its view comes to wait.
  waiting = { };
};
```

A FileView's `text()` or `data()` taken as a value after its `reload()`, in
one function of its QML or the JavaScript beside it, waits for the load
that reload began: the view says `blockAllReads: true`, or its
`waitForJob()` stands between the two, as [conventions.md][9] says.

Its names say the glossary's words, as core's do, through a check that reads
the glossary of the core it locks:

```nix
no-name-says-a-replaced-word = core.lib.namesSayTheGlossary pkgs {
  names = [ "my-tool-passes-clippy" ];
  otherSenses."vm-apps-come-first" = "app is systemd's app.slice, by its name";
  waiting."the-line-stays-quick" = "Repos: line to connection";
};
```

`names` is every check's and option's name. A name kept as another sense or
as a waiting rename says why, and one no longer found fails, so what's kept
only shrinks. The [glossary][4] says what each word means.

## Taking New Pins

The machine repository follows core.nix's pins, so updating is one input:

```sh
nix flake update core
```

A machine whose account imports `merge-ready` has `merge-net` on its PATH, so a
change written there is gated and merged from there, with no net running on
it: `merge-net needs` says which VM tests run first, and `merge-net ready`
whether the change may merge. An account that imports `merge-net`, the net
under main, has it already.

A machine whose account imports `lock-follows` opens core.nix's lock pull
requests by itself: every 15 minutes it compares the mycelium rev main locks
with the commit mycelium's green branch names, the newest whose checks all
passed, and once main is behind it opens a pull request locking mycelium
alone there, ready, and lands it itself, as its writer, with no person
reading it: it runs the gate once at the pull request's head, with each VM
test `merge-net needs` names to run first, and merges it once `merge-net
ready` passes there. It merges only its own commit, moving mycelium's rev,
narHash and lastModified alone, to a rev at or behind the green ref on the
first-parent line of the branch the lock follows, and says each merge in its
run's line with both revs. A merge train landed these until 7 December 2026.
What keeps one from merging is said as `held` in the run's line. While one of its
own is open ready it opens no other, and closing one by hand declines only
that rev. One opened over two hours ago, or one main's lock moved under, is
said stuck: the run fails, with a line on stderr naming it, every quarter
hour until it lands or is closed. Setting
`jitsusama.lock-follows.merge = false` leaves each one opened to a hand, and
`jitsusama.lock-follows.ready = false` puts a person back before each lands.
Its inputs are `jitsusama.lock-follows.inputs`,
the branch `jitsusama.lock-follows.green` (null follows the newest), and
each run adds a line to
`runs.jsonl` in its state folder.

[1]: ../examples/
[2]: hardware.md
[3]: testing.md
[4]: glossary.md
[5]: conventions.md#long-files-say-why
[6]: conventions.md#scripts-stay-files
[7]: conventions.md#a-failed-read-says-so
[8]: architecture.md#the-librarys-interface
[9]: conventions.md#a-read-after-a-reload-waits-for-it
