# AGENTS.md

core.nix is the shared library behind Joel's machines: NixOS, nix-darwin and
home-manager modules, and the roles that group them. Machines live in the
repositories that build on it, which core.nix never names. It is plain Nix:
no framework, and nothing found by scanning the file tree.

## Map

| Path                | Holds                                                     |
| ------------------- | --------------------------------------------------------- |
| `flake.nix`         | the index: every module, role and input, by module system |
| `home-modules.nix`, `darwin-modules.nix`, `nixos-modules.nix` | the lists `flake.nix` reads: a module system's modules, roles and hardware |
| `modules/<tool>/`   | one tool: a module per system, its config files, checks   |
| `roles/<role>/`     | what a machine is for: imports only, one file per system  |
| `hardware/<model>/` | one machine model's needs, and the kernel it runs         |
| `examples/`         | machines built only from the outputs, as a consumer would |
| `tests/`            | VM tests, check scripts, stand-ins, shared test pieces    |
| `tools/`            | the dev shell's own programs, for changing core.nix       |
| `checks.nix`        | what `nix flake check` runs: every folder's `checks.nix`  |
| `check-descriptions/` | what each check proves, a file named for each          |
| `treefmt.nix`       | what `nix fmt` runs                                       |
| `docs/`             | architecture, conventions, guides and decision records    |
| `.agents/skills/`   | how to do this repository's recurring jobs, step by step  |
| `.pi/merge-gate.json` | the gate the harness runs before it merges a change here |

A file's name says its module system: `home.nix` (home-manager), `darwin.nix`
(nix-darwin), `nixos.nix` (NixOS) or `system.nix` (both NixOS and
nix-darwin). To learn how any file fits, search `flake.nix` and the three
lists it reads for its path. The
words machine, role, module, hardware, identity and account have one
meaning each; [docs/glossary.md][15] defines them, and every other thing's
name. A name for something new comes from it, or is added to it.

## Where a Case Is Proven

Checks follow [The Pyramid][16] in docs/testing.md, and every case goes in
its lowest tier that can show it, as [Earning a Check][17] says. Read both
before adding a test.

- Logic is proven in Qt's own engine or offscreen Quickshell, over cases in
  `modules/quickshell/tests/`, in under a second each ([The Desktop's Logic][18]). A view that
  works something out moves it into a `.js` beside it, where they reach it.
- What the desktop does on niri that needs no system service, a surface
  landing as niri's layer or what a bind runs, is proven on a nested niri in
  the build sandbox, in seconds ([The Desktop on niri][19]).
- A VM test proves wiring alone: one path through each connection, a unit
  starting with its config or a key reaching niri's binds
  ([Virtual Machines][20]). Its many cases go in the tiers above.
- A VM test past about two minutes or twenty subtests splits by area.
  `every-vm-test-keeps-to-the-pyramid` fails on one that grows past twenty,
  and the few past it today may only shrink.
- A check that repeats another's signal goes.

## Rules

- Every connection must be followable by opening files. Name each new module,
  role or hardware in the list of its module system (`home-modules.nix`,
  `darwin-modules.nix` or `nixos-modules.nix`), which `flake.nix` reads, in
  alphabetical order within its group.
  Never discover files, look modules up by string, or use `specialArgs`. The
  exceptions are a rule's waiting folder, read whole by
  `tests/rules/waiting.nix`, `check-descriptions/`, read whole by
  `tests/repository/descriptions.nix`, and the net's quarantine list in
  `tools/merge-net/quarantine/`, read whole by `modules/quarantine-list`,
  the crate every tool holding tests to it reads it through,
  for the reason `docs/architecture.md` gives.
- A file that needs a flake input, or core's own modules, takes them by name
  as an outer function, `{ wallpapers }: { pkgs, ... }: { ... }`, and
  its line in that list gives them through `moduleFrom`, so the result can be imported
  twice and named in `disabledModules`.
- A module configures one tool. A role only imports, and a system role adds
  its home-manager half with `home-manager.sharedModules`.
- No `enable` options on modules: importing is choosing. Options are only for
  settings that differ between machines, under `jitsusama.<name>`.
- The outputs and the `jitsusama.*` options are the public interface. Never
  add a function that builds a machine; machine repositories call
  `nixosSystem` and `darwinSystem` themselves.
- Never rely on the order modules are imported in. When order matters, say so
  with `lib.mkBefore`, `lib.mkAfter` or `lib.mkOrder`.
- Keep an application's config in its own format beside its module and read
  it in; don't translate it into Nix. A script past a few lines, a VM test's
  included, is a file in its own language too, linted and tested on its own.
- Never declare a setting another tool writes, and never put a secret or
  application state in a Nix value.
- Name nothing that builds on core.nix, anywhere in it: no machine, no machine
  repository, no employer. They name core.nix instead. `stands-alone` fails on
  it.
- Anything that puts something on a screen, or that Joel types or presses,
  follows [docs/design.md][9] and isn't done until it meets its Quality Bar:
  load the `aesthetic` skill ([modules/theme/SKILL.md][10]) and read the
  principles before designing it, and judge it by them rather than asking
  Joel to look. Surfaces name the
  theme's roles and faces, never a colour or a font, and a new program goes
  through its checklist. A website, any page or app in a browser, is built
  to the `web-design` skill too ([modules/theme/web/skill/SKILL.md][22]),
  on the theme's web kit. A theme from elsewhere is
  translated with the `translate-a-theme` skill.
- Comments say why, in full sentences. A file opens with a comment saying
  what it is for when its path alone doesn't.
- Lines stop at 100 characters; `nix fmt` decides the rest of the layout.

## Commands

```sh
nix fmt                                # format, and lint every language strictly
nix-offload there --here-when-idle . checks.x86_64-linux.<name>  # a check, as you go
run-subtests vm-desktop-<area> <words> # a VM test's tests named, in seconds
shell-preview --type <words>           # the shell from the working copy, in a niri window
changed-checks                         # names and builds what the change touched, VM tests aside
bash tools/rules-here/rules-here.sh    # every rule that's a script over the tree, in a minute
# each changed Rust line undone: an hour's builds, so on a Linux builder, where a line only
# macOS builds reads as missed, and a folder it says it kept stays on the builder
nix-offload there --run -- nix develop -c bash tools/red-here/red-here.sh BASE
merge-net needs                        # whether the change runs VM tests before merging
merge-net needs --touched              # while the gate runs: every VM test the change
# touches, moved or not, at once and with no evaluation, so one can be started then
# rather than after the gate is green; the plain ask says the same list first
nix run .#merge-net -- needs --touched # the same, where this machine's merge-net is
# older than the tree's and refuses --touched; nix builds the tree's own first
nix flake check --keep-going           # every check at once; no merge needs it
```

A check built as you go goes to a builder, with the working tree's changes,
and builds here only while this machine is idle; never `nix build` it here,
where each evaluates the flake beside Joel's work. `merge-net ready` is the
one that does, on x86_64-linux alone: it builds the few checks
`tools/merge-net/at-the-merge.txt` names at what a head lands as, each
reading the tree's text, no more of the flake than its checks' names, or
the text of a locked input, which is fetched once after its lock moves,
in seconds where the store holds code-health and minutes where it
doesn't. For a head under `mycelium/` whose merged run is named and whose
files main has moved since, it lints the merged tree here as well, with clippy as
main's check asks it, in that tree's own shell, for fifteen minutes at most (`docs/net.md`).
The checks' build is stopped at fifteen minutes, or at thirty seconds for each
check it builds where that is longer, up to an hour, however many nix build it at
once, and a head whose
checks fail has main built the same way. Where a builder fails, at the merge or at
main, the same checks are built once more there first, under that limit anew
(`tools/merge-net/src/ready/merged/again.rs`). Where a builder fails at main too, each
check is built alone there, fifteen minutes at most over all of them, and a head
that fails only what main fails, and the same way, merges with main's red named:
main's own red holds no head. Where the merge fails for a held count alone, it builds
there twice more under that limit, and the count's check once at the main the head's gate
was joined on where this machine never built it, fifteen minutes at most
(`tools/merge-net/src/ready/merged/held/fits.rs`). On a Mac it builds none of them, says so,
and the head passes unweighed. On any machine, a `merge-net` older than the one
origin's main builds, asked of a head main doesn't hold yet, first builds main's and hands
it the ask
(`tools/merge-net/src/ready/handed.rs`): one crate, in seconds where the store
holds it and minutes where it doesn't, stopped at fifteen, again where main moves
merge-net under the ask, four times at the most, and only in a checkout
whose origin is the repository merge-net watches. One built before 7 December 2026 can't
hand over: it refuses with the `nix build` to run (`docs/net.md`). Where no `needs` line
kept names what
a head runs, it asks `merge-net needs` of the head itself, stopped at a minute
(`tools/merge-net/src/ready/own/asks.rs`). Asked of a head whose run of changed-checks
it started itself, from the tree that run goes in, it builds nothing and waits for the
run to end before it answers, 45 minutes at the longest, saying so as it begins and
each five minutes (`tools/merge-net/src/ready/turn.rs`): a caller that stops the ask
while it waits stops only the wait, and a run stopped under it ends the ask with no
yes and starts none. A head whose pass main's moves left stale merges on
that pass where git merges it onto main with no conflict, with only the
checks that judge the whole tree built at the merge, and the net judges
the two changes together after it (`tools/merge-net/src/ready/once.rs`).
Where the two share `flake.nix`, one of the module lists it reads, `flake.lock` or a list
beside another file, the change took a
path away that what main moved still names once merged
(`tools/merge-net/src/ready/hangs.rs`), or a run of its own at the head failed or still goes,
on a machine that builds its own checks it builds more for such a head: each check that
pass named, VM tests apart, which takes minutes where main's moves reach them
(`tools/merge-net/src/ready/overlap.rs`), but none of them where all that
reaches the change is files both moved that no build compiles, each QML, a
script beside it or prose, and the pass was no more than ninety minutes
behind main when `ready` first weighed it, no more than ninety minutes ago
(`tools/merge-net/src/ready/weighed/pass.rs`); and where main moved a nix file among
them it evaluates the checks' names at the pass and at the merge, to build each
check main has added (`tools/merge-net/src/ready/added.rs`). Once that build passes it isn't
made again while main moves nothing that reaches the change, as any pass is judged, and no
lock, `flake.nix` or one of the module lists it reads, a far crate's own lock apart;
until ten minutes after it passes it stands through what does reach the
change too, where that is only files both moved that no build compiles
(`tools/merge-net/src/ready/weighed.rs`). For such a head behind main whose
`needs` named VM tests, and that nothing cheaper refuses, it evaluates those
tests too, at the head and at the merge, to say whether each is the same build
there (`tools/merge-net/src/ready/carried.rs`). Where such a head is behind main and
isn't weighed at the merge, `ready` commits in the asking tree only where its asker set
`MERGE_NET_TAKES_MAIN_IN=1`, and otherwise says how to ask: at the head asked of,
on a branch other than main, asked from its top, with nothing uncommitted and no run
going, where the merge clashes nowhere and writes over no file that isn't committed,
it merges origin's main in, starts the run at the head that makes and pushes
nothing (`tools/merge-net/src/ready/brought.rs`). For any head whose `needs` named a VM
test that keeps no pass at it and one at an earlier commit of the same change, it
evaluates that test at both, to say whether the pass stands at the head
(`tools/merge-net/src/ready/carried/before.rs`).

Prove a change with the cheapest check that shows it while editing, and run
everything once, before pushing, never after each edit:

| Changed         | While editing, in seconds                         | Before pushing             |
| --------------- | ------------------------------------------------- | -------------------------- |
| Shell logic     | its case in Qt's engine or offscreen, `quickshell-passes-qmllint` | `changed-checks`, `run-subtests` on the subtests that reach it |
| A shell surface | `shell-preview`, its nested-niri check, `run-subtests` | `run-subtests --there` on its `vm-desktop-<area>`, `shots-changed` on its gallery |
| A Rust crate    | `cargo test`, then `<crate>-passes-clippy`        | its VM test's subtests, if any |
| A theme         | `a-faint-theme-is-refused`, `a-theme-changes-everything` | the galleries it changes, `shots-changed` |
| The kernel      | `kernel-settings-hold-<model>`                    | the machine's kernel       |
| A module        | `example-nixos`, `example-laptop`, `example-apple-laptop`, `example-darwin` | |
| Any script      | `nix fmt`, its own check                          |                            |

`changed-checks` names each check whose derivation the change moved from its
merge base with origin's main, and `nix build --dry-run` on a check says what
it would build, so a change that reaches a VM test is seen before it's paid
for. Watching a check fail is done
the same narrow way, never by copying the tree and running everything.

A change is done when the checks it touched pass locally: those
`changed-checks` names, VM tests aside; the subtests of each VM test that owns
a file it touches, which `merge-net needs` names, with `run-subtests --there`;
and the VM tests
`merge-net needs` names, whole. Its machine builds with core pointed at the
checkout too. The net runs the other VM tests after the merge and tells
whoever merged since the last green of one that breaks. A `flake.lock` change
runs those too: its VM tests first unless it moves only inputs
`tools/merge-net/lock-after.txt` names.
None needs `nix flake check`: a whole run evaluates every check, about 15
minutes and over 20 GB on a machine other work shares. There's no CI, and nothing runs
on a schedule but the net, which follows main ([docs/net.md][30]). A
refactor is done when the machine repositories' machines evaluate to the same
derivations as before. A new check has to earn its place. All of
it is in [docs/testing.md][1], and what stands before a merge and the net
after it in [docs/net.md][30]. How to spend the shared builders, and the
targets that keep the cycle fast, are in [docs/delivery.md][21]: read it
before sending a VM run. Every session holds those targets: a merge on the
machine in a median 18 minutes, a non-boot change merged 20 minutes after
its last commit, a VM run waiting under 2 for a builder, and a broken merge
caught within the hour.

## Commits

Conventional Commits, scoped to the module, role or document touched:
`feat(kitty): ...`, `fix(zsh): ...`, `docs(architecture): ...`. Subjects are
imperative and at most 50 characters; bodies say what and why, wrapped at 72.
Renaming or removing an output or a `jitsusama.*` option is breaking: mark it
`!`.

## More

- [docs/architecture.md][2]: how the pieces connect, how to trace them
- [docs/glossary.md][15]: what every thing is called, once
- [docs/conventions.md][3]: the rules, with their reasons
- [docs/modules.md][4]: adding a module or a role, and changing one from a
  machine repository
- [docs/daemons.md][25]: the shape every daemon takes, its socket, names and
  interface
- [docs/commands.md][26]: the shape every command takes, for Joel in a
  terminal and for a machine through a pipe
- [docs/machines.md][5]: building a machine from core.nix
- [docs/kernel.md][7]: the kernel, its patches and settings, and changing
  them
- [docs/hardware.md][8]: each machine model, where its workarounds come from,
  and what's left
- [modules/theme/SKILL.md][10]: Joel's aesthetic, and how to judge a design
  by it
- [modules/theme/web/skill/SKILL.md][22]: how a website is built to it, and
  the kit the theme writes for one
- [docs/design.md][9]: how everything on a screen looks, reads and behaves
- [docs/decisions/][6]: why the design is what it is
- The ten modules that are programs of their own keep a guide beside their
  code, read before changing them: [the disk account][31],
  [the disk guard][11], [the eero][23],
  [the guide][12], [the local sites][28], [the margin cat][27],
  [the network][29], [the shell][13], [spend-watch][14] and [WARP][24]

[1]: docs/testing.md
[2]: docs/architecture.md
[3]: docs/conventions.md
[4]: docs/modules.md
[5]: docs/machines.md
[6]: docs/decisions/
[7]: docs/kernel.md
[8]: docs/hardware.md
[9]: docs/design.md
[10]: modules/theme/SKILL.md
[11]: modules/disk-guard/AGENTS.md
[12]: modules/guide/AGENTS.md
[13]: modules/quickshell/AGENTS.md
[14]: modules/spend-watch/AGENTS.md
[15]: docs/glossary.md
[16]: docs/testing.md#the-pyramid
[17]: docs/testing.md#earning-a-check
[18]: docs/testing.md#the-desktops-logic
[19]: docs/testing.md#the-desktop-on-niri
[20]: docs/testing.md#virtual-machines
[21]: docs/delivery.md
[22]: modules/theme/web/skill/SKILL.md
[23]: modules/eero/AGENTS.md
[24]: modules/warp/AGENTS.md
[25]: docs/daemons.md
[26]: docs/commands.md
[27]: modules/margin-cat/AGENTS.md
[28]: modules/local-sites/AGENTS.md
[29]: modules/net/AGENTS.md
[30]: docs/net.md
[31]: modules/disk-account/AGENTS.md
