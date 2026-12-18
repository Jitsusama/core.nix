# pi as a Windowed Session Runs It

`default.nix` builds pi with the patches beside it, applied exactly and
never fuzzed, each saying at its top what it changes and why. A host's pi
takes none of them; its own are in ../host-patches. Each has a check in
`checks.nix` that runs the patched pi, under a name beginning
`pi-windowed-`, which pi's own checks.nix gathers, and the flake gives
the build to a repository built on core as `lib.windowedPi`. A check's
test is the `.mjs` of its name here, beside the patch it holds, and
`pi-windowed-starts.mjs` makes the starts the three tests of how pi
starts share, and `pi-windowed-held.mjs` holds what the test of a start
held at a gate is made of.

`over-the-loader/` keeps the windowed patches written over the host's
loader patches below, which the build lays after them. Its one patch
holds a start at a gate its launcher names (`PI_GO_FD`), loading ahead
the factories the patched loader shares across folders, so a launcher
that takes a second to learn where a session works spends it beside pi's
load rather than before it; `pi-windowed-starts-at-a-go` runs its test,
the `.mjs` of that name here. No form of it is kept for pi 1.10, whose
build takes none of the loader's patches, so it sits apart from the
patches the forms' check reads.

`pi-windowed-lets-go-of-its-first-session` and
`pi-windowed-stale-context-holds-no-session` start pi on a pty python
makes, since only an interactive pi keeps what its start made reachable
while it waits, so they run on Linux alone.

The build also takes the host's three patches of pi's extension loader,
from ../host-patches as they stand, so a package that says its state is
keyed has each module its extensions import evaluated once at a start
rather than once for each extension. They stay the host's files, changed
for both builds at once, and `pi-windowed-shares-keyed-modules` runs the
host's tests of them on this build. It takes the host's patch of a
provider's handoff to another model after output began the same way, and
`pi-windowed-takes-a-mid-output-handoff` runs the host's test of it on
this build. `pi-windowed-takes-what-was-made-ahead`
holds that the patched loader still reads what the harness's build made
ahead for it, on the pi a session of a machine that takes the harness as a
path runs, by the `.sh` of its name here.
`pi-windowed-loads-the-built-harness-as-its-source` holds, on that same
pi, that the harness's extensions as its build built them register what
their source registers and that neither load turns a file again, by the
`.sh` of its name here, which runs the harness's own script
(../harness-whole/built-registers-as-source.sh) once it has held that this
way of loading runs a module two extensions share once for a small package
that says `pi.sessionStateKeyed`, twice for one that doesn't, and that the
harness's manifest says it, so the loads go the keyed way.

`on-1-10/` keeps the windowed patches as they apply to pi 1.10.0,
and nothing else of the build above: what each adds and removes is what
its patch here does, and only the lines around differ. core's own pi is
older, and a repository built on core whose pi is 1.10 names them there
by path, over its own patches. Its `default.nix` builds pi's own 1.10.0
with those alone, exactly, taking none of the host's patches, and
`pi-windowed-patches-hold-on-pi-1-10` runs the five tests here on that
build. A change to a patch here is made to its form there in the same
change, which `pi-windowed-forms-make-the-same-change` holds by the
`.sh` of its name here, shown to fail on each difference by the
`-tells.sh` beside it, and the folder goes once core's own pi is 1.10
and the patches here are those.
