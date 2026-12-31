---
name: meet-a-new-upstream
description: >
  Carry core.nix onto a new release of something it changes (nixpkgs, the
  kernel, niri, Qt, a tool it patches): find every place core changes it,
  read what the new release brought, judge each patch, workaround and
  setting by what it is for, drop what upstream now does, rewrite what no
  longer fits, take up what is new and worth having, and prove it on every
  machine. Use with take-new-inputs, or whenever a package core patches
  moves to a new version.
---

# Meet a New Upstream

An update is done when every machine gets what each of core's changes was
for, on the new code, with the least of core's own code left to carry. It
isn't done when the patches apply: a patch can apply and do nothing, or
fail to apply when upstream already fixed what it fixed. So every patch,
workaround and setting is judged by what it is for, against the new
code, never by whether its text still fits.

take-new-inputs says when and how to move the lock. This skill is how to
meet what the move brings, for each package core changes, and it holds for
a single package's release just as well.

## 1. Find Everything Core Changes

Before building anything, list every place core changes the package, for
every machine, not only the shared module. A package is often changed in
more than one place: the kernel takes `modules/kernel`'s patches, then each
model's under `hardware/<model>/` (the XPS 14's `kernel/local.nix`,
`kernel/next.nix` and `camera/camera.nix`, the Surface Laptop 4's
`nixos.nix`), each in its own order. Search for the package's name and for
`patches`, `kernelPatches`, `overrideAttrs`, `postPatch` and
`substituteInPlace` across `modules/` and `hardware/`, and for what core
reads from inside the package: a file under its `share/` it rewrites, or a
private header a plugin compiles against. Neovim 0.13 renamed its desktop
entry to `org.neovim.nvim.desktop`, which the neovim module rewrote by its
old name, and Qt 6.12 made private a call the shell's heap reader made.
Read the lists
that apply them, in the order they apply. Write the list down with each
entry's purpose, in a word, taken from its header or the comment beside
it. A later build failure in a list you never read is the costliest way
to find it.

## 2. Read What the New Release Brought

Read the release notes, the changelog and the log between the old and new
versions, for each package on the list. Look for four things:

- **What fixes our problems:** a commit with the same aim as one of our
  patches or workarounds, often in other words. Search the log for the
  function and file a patch touches.
- **What moves under our changes:** a renamed function, file, option,
  scope or unit, a rewritten routine, a new default. These are where a
  patch stops applying or, worse, applies and stops working.
- **What is new and worth having:** a feature or setting that does what a
  patch of ours approximated, or gives Joel something better. A new
  upstream mechanism usually beats our patch on top of the old one.
- **What it tests now:** new upstream tests over code a patch changes
  say what behaviour upstream holds itself to, and a patch must keep them
  passing or say why it changes them.

## 3. Judge Each Change by Its Purpose

For every patch, workaround, setting and pin on the list, apply it to the
new source in its real order, with the patches before it applied, then
decide:

| What you find | What to do |
| --- | --- |
| It reverses cleanly, or upstream fixed the same problem another way | Drop it, with its entry in the list, its README row and every doc line that names it. |
| It applies, and the code it relies on is unchanged | Keep it, and check the comment's claims (a version it names, "upstream hasn't this yet") still hold. |
| It applies, but the code around it changed | Read the new code: confirm it still does what it's for, or rewrite it to. A clean apply proves nothing here. |
| It fails, and upstream solved only part of it | Keep the part upstream lacks, drop the rest, and say which is which in its header. |
| It fails, and the problem is still there | Rewrite it for the new code, to the same effect, and build its tests. |
| A newer upstream release of the patch exists (BORE, a series) | Take the author's release for the new version, preferring stable over testing. |
| A new upstream feature does its job better | Move to the feature, and drop the patch. |

Apply with `patch -p1 --dry-run` first, then `-R --dry-run` to see whether
the new source already holds it. Do this on a partial source, extracting
only the files the patches touch (`modules/kernel/tests/kernel-source-files.sh`
does it for the kernel), so a check of thirty patches takes seconds rather
than a build. Every change of the kind in the last five rows is a commit
that says what upstream did and how core meets it.

## 4. Fit the Rest to the New Release

- A check, test or stand-in that reads a name upstream changed (a unit, a
  scope, a socket, a log line) reads the new one.
- Upstream's new tests over code a patch changes must pass with the patch.
  Where the patch changes their expectation on purpose, change the test in
  the same patch, and say why in its header.
- Settings are checked against the new defaults: a setting that now
  matches upstream's default goes, and a new option worth setting is set,
  following the module's rules.
- Every comment, README and doc that names the old version, counts the
  patches or says what upstream lacks is brought up to date in the same
  commit.

## 5. Build Wide and Watch the First Failure

Build every machine's whole system with core pointed at the tree, with
`--keep-going`, on a builder where one is free. On a small machine run
one job at a time. Watch the log for the first `error:` or `FAILED`, not
for the build's end: a failure an hour in is an hour lost when the
watch waits for the end. When one appears, read why (`nix log` on the
derivation), go back to step 3 for the change at fault, and check the
same kind of change on every other machine before building again. A
dependency failure is not a cause: find the one derivation whose builder
failed. A test failing in core's own code, where the change moved nothing
it reads, is first checked against main: a fix for a flaky test may have
landed there since the branch was cut, and merging main in takes it.

## 6. Say What Changed, Change by Change

The pull request's description, under take-new-inputs, lists each change
by what it is for and what became of it: dropped because upstream does
it, rewritten for the new code, kept, or replaced by an upstream feature.
Joel reads which of his fixes are now upstream's and what new behaviour
he gets, without opening the diff.
