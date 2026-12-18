# Conventions

The rules core.nix is written to. The machine repositories follow the same ones,
so code reads the same wherever it lives.

## Every Connection Can Be Followed

A reader who opens any file must be able to find out how it fits by opening
other files. So:

- `flake.nix` names every module and role, each module system's in a list it
  reads from a file beside it (`home-modules.nix`, `darwin-modules.nix`,
  `nixos-modules.nix`), and nothing is found by reading the file tree.
- A file that needs a flake input, or core's own modules, takes them by name
  as an outer function, and its line in that list is the only place that
  gives them, through `moduleFrom`. There is no `specialArgs`.
- Modules are referred to by path or by a name `flake.nix` defines, never by
  a string looked up somewhere else.
- No framework, helper library or wrapper stands between a machine and the
  stock builders.

## Names

- One word per concept within its context, with no synonyms, used the same
  way in code, directories, docs, on screen and in what agents say. The
  [glossary][3] lists them, context by context.
- A module is named after the program or subsystem it configures (`kitty`,
  `zsh`, `fonts`), never after an abstraction.
- A role is named after what a machine is for: `base`, `workstation`,
  `graphical`, `laptop`.
- No prefixes. The output and the directory already say what kind of thing a
  name is, and two names in `flake.nix` can't collide.

## A Directory per Tool, a File per Module System

Each tool has one directory under `modules/`, holding a module for each
system it configures and its own configuration files. The file name says
which system: `home.nix` for home-manager, `darwin.nix` for nix-darwin,
`nixos.nix` for NixOS, and `system.nix` for one module that works on both
NixOS and nix-darwin. Roles follow the same naming under `roles/`.

A module configures one tool and nothing else, apart from the small hooks
that tool needs in another, such as a zsh plugin or a git ignore pattern.

## Choosing Is Importing

A machine gets a tool by importing its module, usually through a role.
Modules have no `enable` switch of their own: an `imports` line is the
choice, and leaving the line out is how a machine goes without.

Options are declared only for settings that differ between machines, such as
identity, under `jitsusama.*`. They are the extension points a machine
repository is meant to set. A machine repository's own options live under a
namespace of its own.

## Roles Only Import

A role is a module whose body is an `imports` list, plus, for a system role,
the `home-manager.sharedModules` that give every account its home-manager
half. Settings belong in a module, so that every setting has exactly one home
and a role can be read at a glance. A role builds on a smaller one by
importing it: `workstation` imports `base`.

## Order Is Never Assumed

The module system merges lists in an order that depends on how modules are
nested, so moving a module into a role, or a role into another, can reorder a
list without changing anything else. No module may rely on that order. When
order matters, for start-up code that needs another tool on the path first,
say, the module says so with `lib.mkBefore`, `lib.mkAfter` or `lib.mkOrder`.

## Config Files Stay Files

An application's configuration stays in its own format beside its module
(`init.lua`, `config.kdl`, `kitty.conf`), read in with `builtins.readFile` or
linked as a source. Translating it into Nix attribute sets hides it from the
application's documentation and from its own validators.

## Scripts Stay Files

A script past a few lines, a VM test's included, is a file in its own
language (`.py`, `.sh`, `.qml`), and Nix reads it in or runs it by path.
Inside a Nix string it can't be linted, imported, run alone or tested, and
an editor reads it as text. Store paths reach it as arguments, the
environment, or a placeholder swapped in by `builtins.replaceStrings`, as
`tools/shots-changed/shots-changed.nix` does. A file is held to its language's strictest
linter through `nix fmt`, as [testing.md][1] lists them, so a writer
that lints as it builds, such as `writers.writePython3`, has that turned
off. Its tests are a file of their own that a check runs, as
`tools/run-subtests/run-subtests-test.py` is. A build phase of a line or two stays
inline, since it reads as part of the derivation.

`programs-live-in-their-own-files` holds it: a Nix string of more than five
lines that runs as shell, or opens as QML, Python or polkit's JavaScript,
fails it. A splice of values may stay, a shell string of at most ten lines
with at most one branch, loop, pipe or `$(...)`, such as a check that copies
its files in and runs a program on them. So may a string whose comment
above says why, in a sentence beginning "Kept in Nix because". Those in
strings before the rule wait, counted by file, in
`tests/rules/programs-live-in-their-own-files-waiting/`, and a count only
falls.

## Long Files Say Why

A code file past 800 lines, or a folder of more than 40 entries, is split by
what changes for one reason, or says why it stays whole: a file in its
opening comment, in a sentence beginning "Long because", and a folder in its
README.md or AGENTS.md, in one beginning "Many entries because". One that
grew past them is usually several things that grew together, which a reader
has to tell apart before they find the one they came for. A table, or a folder
of one list's entries such as `check-descriptions/`, is a reason; a file that
only grew isn't.
`every-long-file-says-why` holds it, and those over before the rule wait in
`tests/rules/every-long-file-says-why-waiting/` while they're split, a
list that only shrinks.

## Rules Can Be Said Whole

A folder's AGENTS.md is read by every session that works there, before it
does anything else, so a line added to one is paid for by all of them, every
time. It holds what a session must hold to, in 16 KB at most: that is what
the harness says to a session whole, and past it a session is told the rules
are too long to say and left to read them in pieces. What explains how the
thing works goes in the folder's README.md or under `docs/`, which a session
reads when its work needs them. Rules grow a correction at a time, so adding
one to a file at its limit means taking out one whose reason has gone.
`every-rules-file-can-be-said-whole` holds it, and those over before the rule
wait in `tests/rules/every-rules-file-can-be-said-whole-waiting/`, each at a
size in kilobytes that only falls.

## Applications That Write Their Own Settings

Some applications change their own configuration, and some share a file with
other tools. Five rules keep both working:

1. A file nothing else writes is linked as a plain file.
2. JSON, TOML or YAML that something else also writes is merged in on each
   switch, through the module's `mutableSettings` or home-manager's impure
   config merger, and stays writable.
3. Any other format uses the application's own include, so Nix owns one file
   and the application owns the rest.
4. Link the entries of a folder, never the folder, so the application can add
   files beside them.
5. Secrets and application state are never Nix values: anything in a Nix value
   ends up readable in the Nix store.

A key another tool owns is never declared here at all.

## One Look Everywhere

Everything Joel sees draws itself from `jitsusama.theme`: its colours, its
fonts and its shape, read from one theme file and named by what they mean
(the text, the accent, an alert) rather than by value, as
[docs/design.md][4] sets out. A module writes those into its program's own
format, so the terminal, the compositor's borders, a PIN prompt, a
notification and the lock screen all match, and changing one option changes
them all. A program that can't take the theme's values doesn't get on a
screen.

One program draws the desktop: Quickshell, in `modules/quickshell/`. Its
launcher on Super+Space, notifications, lock screen, polkit prompt, volume and
brightness bars, and the status in the overview's backdrop all read `Theme.qml`,
which `home.nix` renders from the theme. A prompt a program starts as a program
of its own, such as the PIN prompt ssh-tpm-agent asks through `SSH_ASKPASS`, is
a small program that asks the desktop, so it looks like the rest. GTK programs,
the file chooser among them, take the theme's colours from a stylesheet
`modules/gtk/home.nix` writes, and Qt programs take the same through Qt's GTK 3
platform theme, which `modules/qt/home.nix` names. `modules/fontconfig/home.nix`
makes the theme's font the one any program gets when it asks for monospace.

## Projects Bring Their Own Toolchains

A project says which compiler it builds with, in its flake, its
`rust-toolchain.toml` or its `go.mod`, so it builds the same on every machine
and in every build. core installs no compiler or language runtime for projects to
lean on. It may set defaults that make every project's builds faster, such as
mold as Rust's linker, as long as a project's own settings still win. A tool
is installed system-wide only when it's worth having outside any project.

## Nix Is Code

- Code reads top-down in domain language, and vertical space is earned: no
  intermediate variable that only renames an expression.
- Comments say why, in complete sentences. A comment above a file says what
  it is for.
- `nix fmt` decides layout. Lines stop at 100 characters.
- deadnix and statix run with the formatter, so unused bindings and their
  usual mistakes never land.
- A check has to earn its place in the loop; see [Testing][1].

## A Failed Read Says So

A file that can't be read is not a file that holds nothing. Read as empty,
one lost, torn or barred counts no slips, no failures and no answers, so
what it feeds reads as met while nothing was looked at. A program says it
couldn't read, as an error or as a measure left unjudged, and takes a
failure as nothing only where that's true, such as a file not yet written,
with a comment saying why. `every-failed-read-says-why` holds Rust to it:
a `fs::read_to_string` or `fs::read` outside its tests whose failure its
expression takes as nothing (a default, an option, an iterator, a false, a
`let Ok(` whose `else` neither fails nor returns an error, or a match's
own arm taking any error) says why on its statement, on a line of its own
just above it, or on a `let else` block's first line. A default given in
a later statement, or inside another call's argument, isn't seen. Those
before the rule wait, counted by file, in
`tests/rules/every-failed-read-says-why-waiting/`, and a count only
falls.

## A Read After a Reload Waits for It

A Quickshell FileView's `reload()` reads in the background, and its
`text()` or `data()` right after waits for that read only where the view
says `blockAllReads: true`; `blockLoading: true` waits for a view's first
load alone. So a function that reloads a file and reads it at once is
answered with what the file said before, and whatever it decides is a look
behind. A view read that way says `blockAllReads: true`, or the function
calls the view's `waitForJob()` between the two, which waits only where the
view preloads. `every-read-after-a-reload-waits-for-it` holds QML and the
JavaScript beside it to this, one function, handler or binding at a time: a
read whose answer is dropped, which only starts a load, may stand, and a
read in another function than its reload isn't seen. Those before the rule
wait, counted by file, in
`tests/rules/every-read-after-a-reload-waits-for-it-waiting/`, and a count
only falls.

## Hardware Addresses Are Made Up

A test, an example or a doc writes a hardware address no device has: one
like 02:00:00:00:a0:00, which says it was set by hand, or RFC 7042's
00:00:5e:00:53:01 for an example. A real one, beside the network a test
names, says where a machine has been. An address that needs a real maker's
prefix, so a vendor can be named from it, takes a device part plainly made
up and goes on the list `every-hardware-address-is-made-up` keeps, saying
why.

## Checks Before Switches

Nothing is applied to a machine until the checks its change touched pass
locally, which is the only place the checks run. Before switching, compare what changes:

```sh
nix store diff-closures /run/current-system ./result
```

## Native Commands Only

Machines are built and applied with `nixos-rebuild`, `darwin-rebuild` and `nix`.
There is no wrapper script, so every Nix document applies as written.

## Commits

Commits follow [Conventional Commits][2]. The scope is the module, role or
document touched: `feat(kitty):`, `fix(zsh):`, `refactor(workstation):`,
`docs(architecture):`. Renaming or removing an output or a `jitsusama.*`
option breaks the machines that use it, so it is marked with `!`.

[1]: testing.md
[2]: https://www.conventionalcommits.org
[3]: glossary.md
[4]: design.md
