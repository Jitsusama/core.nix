# pi as a Windowed Session Runs It

`default.nix` builds pi with the patches beside it, applied exactly and
never fuzzed, each saying at its top what it changes and why. A host's pi
takes none of them; its own are in ../host-patches. Each has a check in
`checks.nix` that runs the patched pi, under a name beginning
`pi-windowed-`, which pi's own checks.nix gathers, and the flake gives
the build to a repository built on core as `lib.windowedPi`. A check's
test is the `.mjs` of its name here, beside the patch it holds, and
`pi-windowed-starts.mjs` makes the starts the two tests of how pi starts
share.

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
