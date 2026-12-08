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
before it merges ([docs/net.md][net]). Only a lock moving just the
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
   this branch. In that window a machine whose update-to-main follows
   `core/mycelium` builds mycelium's main on core's old nixpkgs, which no
   gate built and no cache holds, so its follows takes `asked = true`,
   merged and switched before the mycelium change merges, since one set
   after it leaves the machine on the build it already took. It gives it
   back once core's main locks a mycelium on the new nixpkgs. A revert of
   the move reopens the window, so the follows takes it again, before the
   move lands again.
   - When mycelium's gate fails on the new nixpkgs, the failure is fixed
     in mycelium, as step 3 fixes core's: a timing bar that fails once on
     a busy builder is run again once, and a failure the same way twice
     is a fault.
   - When this branch is dropped, move mycelium's lock back to core's
     nixpkgs through its gate, or every later mycelium lock in core fails
     the check. The net reverts nothing: it tells whoever merged the
     break, and holds switches where its search settled on that merge
     and the machine doesn't run it yet.
     When that merge is reverted, the revert
     restores both locks; move mycelium's back only once the move is
     dropped, rather than for a revert that lands again.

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
   - The patch naming the waits of the shell's Qt
     (`qtdeclarative-qml-compiled-after-what-it-imports.patch`) fails
     Qt's configure on every target it names that the new Qt lacks, all
     in one run and each in a block of its own, so read them in the
     whole log (`nix log` on the failed derivation) rather than in the
     lines a failed build ends with. Cut those names first, then build
     `qt-compiles-qml-after-what-it-imports`, which prints the lines to
     add for the waits the new Qt lacks. If it says instead that Qt's
     graph isn't as it reads it, the reader
     (`modules/quickshell/tests/qt_qml_waits.py`) needs teaching the new
     graph's shape, with a case for it, before any wait is believed.
     `qt-as-it-comes-is-refused-for-its-waits` holds the waits Qt lacks
     without the patch to the waits the patch names. When it names a wait
     the patch alone has, the wait's target may be one the new Qt no
     longer has, which the failed configure above named: those are cut
     already once that passes. For any other, or when it says Qt
     passed, either Qt needs the wait no longer, its file importing
     the module no more, or gives it itself now, or the reader has
     stopped seeing it, and the check can't tell which. Cut such a
     wait, or the patch and its checks, only once the change in Qt that
     dropped the import or orders the compile is found, or Qt built
     twice without the patch on a busy machine comes out the same; a
     wait cut while Qt still lacks it reopens a race that says nothing.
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
with it, whose every commit passed that gate. When that gate fails, fix
there what fails, as step 2 says. There's no way past it, and the check
refuses a mycelium handed any nixpkgs but core's, as a dropped follows
hands it: any way past would ship either a mycelium no gate built on the
new nixpkgs, or one on the old nixpkgs, which may lack the fix. The bump
carries every mycelium change on main since core last locked it, so where
one of them breaks a VM test the net tells whoever merged the bump, and
holds switches where its search settled on the bump and the machine
doesn't run it yet; a revert of it takes the fix out too.
Land the lock
move on mycelium's main as a commit of its own, before any queued work.
A move of nixpkgs runs every VM test `merge-net needs` names before the
merge, mycelium's among them, since lock-after.txt lets a lock move put
its VM tests after the merge only when it moves mycelium alone.
An urgent move of any other input, such as the kernel's point release,
is gated by `changed-checks` alone where `merge-net needs` names no VM
test ([docs/delivery.md][delivery]).

[delivery]: ../../../docs/delivery.md
[kernel]: ../../../docs/kernel.md
[machines]: ../../../docs/machines.md
[net]: ../../../docs/net.md
[testing]: ../../../docs/testing.md
