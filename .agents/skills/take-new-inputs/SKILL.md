---
name: take-new-inputs
description: >
  Take every flake input to its newest, once a week or at once for a
  security fix: update the lock, fix what the new nixpkgs and home-manager
  break, check the inputs pinned by commit and the kernel's point release,
  run everything on the builders, and merge. Use when asked to update the
  inputs, bump nixpkgs, take new pins, or when the lock is a week old.
---

# Take New Inputs

Software that isn't updated is the easiest way into a machine: a fix that
upstream shipped weeks ago does nothing for one still running the old
release. So core.nix takes every input to its newest each weekend, and at
once when a fix for something its machines run is announced. A bump moves
inputs every check reads, so `changed-checks` and `merge-net needs` name
nearly every check and VM test, and step 6 builds them all on the builders
before it merges ([docs/testing.md][testing]). Only a lock moving just the
inputs `tools/merge-net/lock-after.txt` names runs its VM tests after the
merge, and a weekly bump moves nixpkgs, which that list leaves out. The
machine repositories take it afterwards with `nix flake update core`
([docs/machines.md][machines]).

The lock rarely updates cleanly: the 7 November bump needed a second
commit, since nixpkgs had dropped the scripted initrd and changed
OpenVINO's build. Fixing what breaks is most of the job, and it needs
judgement, which is why this is a skill and not a script.

## Steps

1. **Cut a tree** at a branch named for the day, such as
   `inputs-to-11-14`, from origin's main.

2. **Update the lock.** `nix flake update` moves every input that follows
   a branch. Inputs pinned by commit or tag in `flake.nix` stay put; step 4
   is for them. Commit the lock alone, as
   `chore(flake): take every input to <date>`, with the date each input
   moved to in the body, from `git diff flake.lock` (`lastModified`).

   mycelium's package runs no tests, since its own gate runs them on the
   nixpkgs its lock names, so core takes it only on core's own nixpkgs,
   which `mycelium-is-tested-on-core-s-nixpkgs` holds. When nixpkgs moved,
   start at once a mycelium change whose `flake.lock` takes core's new
   `nixpkgs` node's `locked` object (its `rev`, `narHash` and
   `lastModified`), copied across by hand with its `original` left as it
   is, since `nix flake update nixpkgs` there may land past core's. Its
   gate builds the package core then fetches. The check fails until core
   locks a mycelium carrying it, so the branch takes mycelium's main with
   `nix flake update mycelium` once that lands, before step 6 runs
   everything. Until this branch merges, core's main can take no mycelium
   on the new nixpkgs: a mycelium change that must reach core sooner rides
   this branch.
   - When mycelium's gate fails on the new nixpkgs, the failure is fixed
     in mycelium, as step 3 fixes core's.
   - When this branch is dropped, or the net reverts its merge, move
     mycelium's lock back to core's nixpkgs through its gate, or every
     later mycelium lock in core fails the check.
   - When an urgent fix dropped mycelium's `inputs.nixpkgs.follows` in
     `flake.nix` (When It's Urgent), put it back here, since the check
     passes without it.

3. **Fix what breaks.** Evaluate before building anything:
   `changed-checks --name-only --no-vm` fails at once on a removed option, a
   renamed package or an assertion. For each break:
   - Read why upstream changed it, in the nixpkgs or home-manager commit
     that did, and meet the change in the module that breaks. Never pin an
     input back to dodge one. A `mkForce` is for upstream turning on what
     a module turns off, such as a unit nixpkgs now enables, and its
     comment says why.
   - A check that only read a setting upstream removed stops reading it.
   - A module that worked around a bug upstream has now fixed drops its
     workaround, and its comment with it. A patch nixpkgs now carries
     itself is dropped, and a patch that no longer applies is rebased on
     the new source.
   - Breaks are independent of each other more often than not: a
     terminal's patch, a test's stand-in module, a unit's new name. Give
     each a tree and a builder of its own and run them side by side,
     then bring the fixes back to the branch.

   Commit the fixes as `fix: meet <month>'s nixpkgs and home-manager`,
   whose body says what each upstream change was and how the module meets
   it.

4. **Look at what's pinned.** Each input pinned by commit or tag has a
   comment saying why, and what it waits for. For each, look for a newer
   release, and whether it carries what the comment waits for; if it does,
   move the pin there, back to a tag where the comment says so. lanzaboote
   and disko decide whether a machine boots, so a move of either runs the
   boot VM tests `merge-net needs` names.

5. **Look at the kernel.** The kernel's point release is named in `stable`
   in `modules/kernel/package.nix`, not taken from nixpkgs, so the lock
   never moves it. Compare it with the newest release of its series in
   kernel.org's `releases.json`. A newer one carries that week's security
   fixes: take it as [docs/kernel.md][kernel] says, under Changing It. The
   kernel has an owner: send them what you found if they aren't you.

6. **Run everything, on the builders.** Commit first, since a builder
   fetches only a commit. Build the formatter on a builder before the
   first `nix fmt`, since a new nixpkgs rebuilds its linters, and
   compiling them here takes the machine from its person. A new Rust
   brings new default lints, so run every `*-passes-clippy` check first with
   `nix-offload there -L --keep-going`: take each suggested line from the
   log, rooting its paths at `crate::`, since a test module can't see a
   path that starts elsewhere, and remove each `expect` it says went
   unfulfilled. Then `merge-net needs`, which names every VM test
   a lock change moves, and `changed-checks --build`, which builds every
   check the change moved, VM tests included, on the builders. A bump
   moves nearly every check, so this is the whole run: start it in the
   background and do step 7 while it goes. A check that fails is read and
   fixed as in step 3, never retried unread; `nix-offload` is retried only
   when it exits 75, its sign of a failure that may pass.

7. **Build the machines.** Each machine repository builds its machines
   with core overridden to the tree, as [docs/testing.md][testing] says
   in Checking a Machine Repository Against a Change. A machine that fails
   to build here would fail to switch. A machine whose configuration
   reads secrets is evaluated through its repository's own check for it.
   A machine that copies its kernel from a builder, rather than building
   it, needs that kernel built and copied before the merge, so its update
   never compiles one.

8. **Merge, and say what moved.** The pull request's description names the
   date each input moved to, every fix and why, and what a person might
   notice. Anything that needs a restart to take effect, such as the
   kernel, the boot loader or the initrd, is named, since it waits for its
   person to restart. Then each machine repository takes the new core,
   with `nix flake update core`, and its own pinned inputs with it. A
   switch that restarts the Nix daemon stops every build on the machine,
   so it waits until the machine's other work has paused.

## When It's Urgent

A security fix announced for something the machines run (the kernel,
OpenSSH, systemd, a browser, the Nix daemon) doesn't wait for the weekend.
Take only that input, or only the kernel's point release, and if
it's nixpkgs, move mycelium's lock with it as step 2 says. That waits on
mycelium's own gate, about half an hour, and core takes mycelium's main
with it, whose every commit passed that gate.

When that gate can't pass in time, read what mycelium would ship from
with the follows dropped: its own lock, at the commit core's lock names,
on each system core builds. A Rust binary carries std and anything else
linked statically, which its runtime closure doesn't list, so read the
derivation's closure. Run it in core's checkout; it stops at a system it
can't read, so a short list never passes for a whole one:

```sh
(
  set -euo pipefail
  rev=$(nix eval --impure --raw --expr \
    '(builtins.fromJSON (builtins.readFile ./flake.lock)).nodes.mycelium.locked.rev')
  for system in x86_64-linux aarch64-linux aarch64-darwin; do
    drv=$(nix eval --impure --raw --expr \
      "(builtins.getFlake \"github:Jitsusama/mycelium/$rev\").packages.$system.default.drvPath")
    echo "== $system $drv"
    nix path-info -r "$drv"
  done
)
```

Look in each list for the package the fix is in, by its name and
version. Any hit means waiting for mycelium's gate, fixing there what
fails, even one only a fetcher's tools hold: OpenSSL is in it through
curl fetching sources, though mycelium links none, and the list can't
tell the two apart. It holds no OpenSSH, browser or Nix daemon, so a fix
in one of those takes the escape. When the fix is in none of it, drop
`inputs.nixpkgs.follows` from mycelium in `flake.nix` for the fix, with
a comment beside it naming the fix and the rev read. Then relock with
mycelium's own nixpkgs, since a plain `nix flake lock` takes nixpkgs'
newest instead:

```sh
rev=$(nix eval --impure --raw --expr \
  '(builtins.fromJSON (builtins.readFile ./flake.lock)).nodes.mycelium.locked.rev')
nix flake lock --override-input mycelium/nixpkgs "github:NixOS/nixpkgs/$(nix eval --impure \
  --raw --expr "(builtins.getFlake \"github:Jitsusama/mycelium/$rev\").inputs.nixpkgs.rev")"
```

Core then ships the gated mycelium at the rev the loop read, on its own
nixpkgs, which the check accepts. The check passes a dropped follows, so
as not to block this escape, and so passes any mycelium lock while it's
dropped: a change that moves mycelium's rev then, lock-follows' among
them, reads the closures again at the new rev and relocks the same way
before it merges. The fix's own change dates the follows' return, and
the next take's step 2 puts it back before it merges. And if
`merge-net needs` names no VM test, `changed-checks` alone gates it
([docs/delivery.md][delivery]).

[delivery]: ../../../docs/delivery.md
[kernel]: ../../../docs/kernel.md
[machines]: ../../../docs/machines.md
[testing]: ../../../docs/testing.md
