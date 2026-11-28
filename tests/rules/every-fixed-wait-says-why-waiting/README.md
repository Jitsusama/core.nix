# Fixed Waits Waiting to Say Why

The test files holding fixed waits that neither poll nor say why before
every-fixed-wait-says-why, each with how many, waiting while each says what
passes while it waits or becomes a wait on its event. The check fails on a
file holding more, and on one holding fewer until its count here is lowered,
so the list only shrinks.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes adding or taking
off different entries never meet in one file.

Many entries because each entry is a file of its own: were the list to grow
past 40, the folder grows with it rather than splitting by what each is for.
