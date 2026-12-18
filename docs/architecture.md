# Architecture

core.nix is a plain flake. Its design rests on one rule: every connection is a
path you can open or a name defined in a file you can open. Nothing is
discovered from the file tree, looked up by a string, or passed in from
somewhere you can't see. A reader who opens any file can find out how it
fits without knowing anything beyond Nix and the module system.

## Vocabulary

Each word has one meaning, used the same way in code, directories and docs.
The words this library is built from (machine, machine repository, module,
role, hardware, identity, theme and account) are in [the glossary][6], with
every other thing's name, each in its context.

Modules are named after the program or subsystem they configure, never after
an abstraction, and no name carries a prefix saying what kind of thing it is:
the output and the directory already say that.

## The Pieces

```text
nixosSystem, in a machine repository           file it opens
├── ./machines/laptop                         the machine's own settings
└── core.nixosModules.workstation              roles/workstation/nixos.nix
    ├── imports nixosModules.base              roles/base/nixos.nix
    │   ├── imports nixosModules.home-manager  modules/home-manager/nixos.nix
    │   └── every account gets homeModules.base
    └── every account gets homeModules.workstation
                                               roles/workstation/home.nix
        ├── imports homeModules.base           roles/base/home.nix
        │   └── imports homeModules.git, ...   modules/git/home.nix
        └── imports homeModules.neovim, ...    modules/neovim/home.nix
```

- **Modules** are ordinary NixOS, nix-darwin or home-manager modules, one
  directory per tool under `modules/`. The file name says which kind each is.
- **Roles** say what a machine is for: `base` for every machine,
  `workstation` for one Joel writes code on, `graphical` for one with a screen
  in front of him, `laptop` for one he carries. A role only imports. A system
  role imports the system modules and adds its home-manager half to every
  account.
- **Hardware** is one machine model: what it needs to run well, in
  `hardware/<model>/nixos.nix`. It decides the kernel. [The hardware
  guide][5] says what each one does.
- **[`flake.nix`][1]** is the index. It names every module and role, by module
  system, and gives each one what it takes. Each module system's list is a
  file it reads from beside it: `home-modules.nix`, `darwin-modules.nix` and
  `nixos-modules.nix`. A change to `flake.nix` itself reaches every check, so
  a list in a file of its own lets a module be added and reach only the
  checks that read that list. What a repository built on core calls,
  `core.lib.<name>`, is read from `lib-outputs.nix` the same way, which
  keeps `flake.nix` short and spares no check: every one reads that file
  ([0014][7]).
- **Machines** live in the machine repositories. They call the stock builders
  with core's roles, their repository's own modules and their own settings,
  and nothing stands in between.

## Module Systems

The file name inside a tool's, role's or hardware's directory says which module
system it belongs to, and which output of `flake.nix` names it. The first
three outputs are each read from the list of that name's module system,
`homeModules` from `home-modules.nix` and so on:

| File         | Module system             | Named in                           |
| ------------ | ------------------------- | ---------------------------------- |
| `home.nix`   | home-manager              | `homeModules`                      |
| `darwin.nix` | nix-darwin                | `darwinModules`                    |
| `nixos.nix`  | NixOS                     | `nixosModules`                     |
| `system.nix` | both NixOS and nix-darwin | `nixosModules` and `darwinModules` |
| `treefmt.nix` | treefmt-nix              | `treefmtModules`                   |

A tool needing settings in more than one system has one file for each, side by
side: zsh has `home.nix` for the shell, `system.nix` for what either system
sets up around it, and `nixos.nix` for the login shell, which only NixOS sets.
`system.nix` exists for settings the two systems spell the same way, such as
zsh's and fonts, so they are written once.

## Roles and Their Two Halves

A machine imports a role once, as a system module. The system role imports
the system modules it needs, and gives its home-manager half to every account
through `home-manager.sharedModules`:

```nix
# roles/workstation/nixos.nix
{ nixosModules, homeModules }:
{
  imports = [ nixosModules.base ];
  home-manager.sharedModules = [ homeModules.workstation ];
}
```

Roles build on one another by importing: `workstation`, `graphical` and
`laptop` all import `base`. A machine playing several imports `base` more than
once, which counts once, because every role has a fixed identity; the next
section explains how.

## How Inputs Reach a File

Most modules need nothing beyond what the module system gives them. A file
that needs a flake input, or core's own modules as a role does, takes exactly
that, by name, as an outer function, and its line in its module system's
list is the only place that gives it:

```nix
# modules/neovim/home.nix
{ neovim-pi }:
{ pkgs, lib, ... }:
{
  # ...
}
```

```nix
# home-modules.nix
neovim = moduleFrom ./modules/neovim/home.nix { inherit neovim-pi; };
```

`moduleFrom` is a few lines in `flake.nix`, which hands it to each list with
the inputs the list's lines take. It gives the result the identity
of its file, as a module imported by path has, so importing it twice counts
once and `disabledModules` can name it. Without that, the module system can't
tell two copies of a function's result apart, and merges both.

There is no `specialArgs` or `extraSpecialArgs`: an argument that arrives
through either can't be traced from the module that uses it.

## Tracing Anything

Every question about where something comes from is answered by search and by
opening files:

- **Where is a module used?** Search its module system's list for its path
  to find its name, then search `roles/` for that name.
- **What does a machine run?** Open the roles it imports, and follow each
  import to a module.
- **Where does an input go?** Search `flake.nix` and the three lists for its
  name; every use is there.
- **Where is a setting made?** Search `modules/` for the option. Each option
  is set where the tool that owns it is configured.

For example, the `prune-branches` git alias on a NixOS workstation: the
machine imports `nixosModules.workstation`, which `nixos-modules.nix` defines
as `roles/workstation/nixos.nix`. That gives every account
`homeModules.workstation`, defined in `home-modules.nix` as
`roles/workstation/home.nix`, which
imports `homeModules.base`, defined as `roles/base/home.nix`, which imports
`homeModules.git`, defined as `modules/git/home.nix`, where the alias is set.

## The Library's Interface

core.nix is used as a library, so what a machine repository may rely on is
fixed:

| A machine repository may rely on | It may not rely on                    |
| -------------------------------- | ------------------------------------- |
| the names of the outputs below   | core's file paths                     |
| the `jitsusama.*` options        | the values core gives other options   |

| Output                       | What it holds                                                   |
| ---------------------------- | --------------------------------------------------------------- |
| `homeModules`                | home-manager modules and roles                                  |
| `darwinModules`              | nix-darwin modules and roles                                    |
| `nixosModules`               | NixOS modules, roles and hardware                               |
| `packages`                   | what core builds itself, for x86_64-linux: the kernel, the guide and its stick |
| `checks`                     | every module and role evaluated, the examples, formatting       |
| `formatter`                  | treefmt, for `nix fmt`                                          |
| `treefmtModules`             | the linters core holds itself to, for a repository's `nix fmt`  |
| `lib`                        | `guide`, a machine's stick; `clippy`, core's Rust lints; `vmHelpers`, what VM tests share; `bareNixosModule` and `bareDarwinModule`, the least machine of each class; `evaluates`, a check that a machine evaluates and no module warns; `namesSayTheGlossary`, names held to the glossary; `docsNameWhatExists`, docs naming only what's there; `checkDescriptions` and `everyCheckIsDescribed`, what each check proves in a file of its own; `commentsNameWhatExists`, code comments naming only what's there; `everyFolderSaysWhatItHolds`, every folder's note; `everyModuleSaysWhoseItIs`, a machine repository's modules each its owner's; `coreIsReadByItsOutputs`, nothing reading core's file paths; `waitingLists`, a rule's waiting list read from its folder; `nodeKeys`, the keeper of the keys sshd lets in on a machine a provider made; `gcpImage`, the program that puts a provider's node image in its cloud project, and `gcpImagePublished`, that image's name, hashes and publish words; `gcpProviderActs`, the program whose verbs a machine holding the provider's account declares as acts, so a session elsewhere signs, makes and joins an image, lays the data snapshot, signs carried objects and reads the provider's state without that account; `nodeStarts`, the program a made machine's mycelium account starts its node by, and `nodeStartsWrittenIn`, the script it is built from; `gcpProviderWrittenIn`, the files the cloud provider is written in, for a check that reads what it makes; `aCallIsOn`, the command that says a call is on; `cargoForAgents`, the cargo a repository's dev shell puts ahead of its own so an agent's build there goes where the machine sends its builds; `gitUpkeep`, the command that runs git's own clean-up in the repositories under the roots it is given; `carryBrings`, the text `pi-carry brings` and a session's word of what its carry leaves are worded in, for a check that holds a unit's reading of them; `piNotes`, the notes every pi of an account reads before a project's, for a machine with no account `homeModules.pi` lays them in; `terminalKit`, where the terminal kit's crate lies; `pytestVmTest`, a VM test written as a file of pytest tests; `shellSource`, the shell's folder and the files a machine's own piece is linted beside, `keyTimes`, the shell's key clock for such a lint, and `qmllintCounted`, qmllint printing every message it counts; `spendWatch`, the command that holds a spend feed to its contract; `emptiesAMachine`, the program that empties a machine of its sessions; `heldCountsLieIn`, the file core's held counts are kept in; `builderRoomWrittenIn`, `staleListMeasureWrittenIn` and `shaperLanesWrittenIn`, three files a check outside core reads the text of |
| `home-manager`, `nix-darwin` | what the machine repositories imported before the outputs above |
| `wallpapers`, `neovim-pi`    | inputs the machine repositories reached through core.nix        |

The last two rows exist only until no machine repository imports them;
`flake.nix` says so beside them.

| Option                             | Means                                                    |
| ---------------------------------- | -------------------------------------------------------- |
| `jitsusama.disk.device`            | the disk to install onto, set per machine                |
| `jitsusama.disk.swapSize`          | the swap file's size, at least the memory's              |
| `jitsusama.disk.metadataPacked`    | when a night packs metadata chunks, how far and how full |
| `jitsusama.disk.chunksShort`       | where a night keeps its word of a disk it left short     |
| `jitsusama.git.emailByRemote`      | the email to commit under where a remote matches a glob  |
| `jitsusama.git.programIncludes`    | files programs include from git's global file themselves |
| `jitsusama.identity.name`          | the name Joel's work is attributed to                    |
| `jitsusama.identity.email`         | the email address it's attributed to, set per repository |
| `jitsusama.kernel.cpu`             | the CPU the kernel is compiled for, set per hardware     |
| `jitsusama.kernel.profile`         | the kernel's AutoFDO profile, recorded per machine       |
| `jitsusama.keyboard.builtIn`       | the machine's own keyboard, set per hardware             |
| `jitsusama.login.account`          | the account signed in at boot, set per machine           |
| `jitsusama.signing.allowedSigners` | every key that signs Joel's work, per machine repository |
| `jitsusama.theme.name`, `.file`    | which theme everything draws in, Osaka Jade by default   |
| `jitsusama.theme.palette.*`        | every colour the theme uses, by the name it gives it     |
| `jitsusama.theme.colours.*`        | what each colour means: text, muted, accent, alert       |
| `jitsusama.theme.terminal.*`       | the terminal's own colours and its sixteen ANSI ones     |
| `jitsusama.theme.shades`           | eight colours from the background to the brightest text  |
| `jitsusama.theme.font.*`           | the faces by kind (mono, serif, sans), and their sizes   |
| `jitsusama.theme.shape.*`          | the border, corners and gaps every surface shares        |
| `jitsusama.theme.window.opacity`   | how opaque a terminal's page is, over the desktop's picture |
| `jitsusama.theme.appearance`       | dark or light, as the desktop tells programs and sites   |
| `jitsusama.theme.icons`            | the Yaru icon theme programs draw icons from             |
| `jitsusama.theme.space.*`          | the unit and the steps every padding and margin names    |
| `jitsusama.theme.type.*`           | the type scale's ratio, its steps, and each face's sizes |
| `jitsusama.theme.motion.*`         | the spring, the curve and the durations of every motion  |
| `jitsusama.theme.marks`            | every mark, by meaning, with its stand-in on a console   |
| `jitsusama.keys.*`                 | every layer's shortcuts, checked for clashes             |
| `jitsusama.niri.binds`             | niri's shortcuts: chord, plain words and action          |
| `jitsusama.mypy.packages`          | the libraries a repository's Python imports, for mypy    |
| `jitsusama.mypy.paths`             | a repository's modules or folders, on mypy's path        |
| `jitsusama.kitty.keys`             | kitty's shortcuts: chord, plain words and action         |
| `jitsusama.keys.neovim`            | Neovim's keys, from `modules/neovim/keys.nix`            |
| `jitsusama.keys.pi`                | pi's keys, from `modules/pi/keys.nix`                    |

Renaming or removing an output or an option is a breaking change. A machine
repository sees it only when it runs `nix flake update core`. [Decision
0005][4] says why the interface is modules and options rather than functions.

## What Is Deliberately Absent

- **A framework.** flake-parts and the dendritic pattern were tried and left
  out; [decision 0001][2] says why.
- **Discovery.** Nothing reads the file tree to find modules. A file that
  neither `flake.nix` nor a list it reads names is not part of the library. A rule's waiting
  folder in `tests/rules/` is read whole, by the check that names it, and so
  are `check-descriptions/`, by `tests/repository/descriptions.nix`, and the
  net's quarantine list in `tools/merge-net/quarantine/`, by
  `modules/quarantine-list`, the crate every tool holding tests to it reads it through, since
  their files are a list's entries, one a file so changes to different
  entries never conflict, rather than connections to follow.
- **`enable` switches on modules.** Importing a module is choosing it;
  [decision 0002][3] says why.
- **Functions that build machines.** Machine repositories call `nixosSystem`
  and `darwinSystem` themselves, so every NixOS and nix-darwin document
  applies as written; [decision 0005][4] says why.

[1]: ../flake.nix
[2]: decisions/0001-plain-flake.md
[3]: decisions/0002-choosing-is-importing.md
[4]: decisions/0005-modules-and-options-are-the-interface.md
[5]: hardware.md
[6]: glossary.md
[7]: decisions/0014-lib-outputs-beside-the-flake.md
